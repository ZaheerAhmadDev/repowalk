//! Explicit, one-shot inference. The worker has no ability to edit the index.
//! No API key in GUI state, prompts, arguments or the saved session.
use super::{Catalog, Index, Kind, View};
use crate::theme as t;
use eframe::egui;
use std::{
    env,
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{mpsc, Arc, Weak},
};

type Answer = Result<String, String>;
#[derive(Default)]
pub struct Assistant {
    open: bool,
    links: Vec<(String, usize)>,
    summary: String,
    cancel: Option<Arc<()>>,
    hosted: bool,
    models: [String; 2],
    context: String,
    question: String,
    label: String,
    answer: Option<Answer>,
    pending: Option<mpsc::Receiver<Answer>>,
}

fn run(hosted: bool, url: String, model: String, prompt: String, cancelled: Weak<()>) -> Answer {
    let mut cmd = Command::new(if cfg!(windows) { "python" } else { "python3" });
    cmd.args([
        "-I",
        "-X",
        "utf8",
        "-c",
        include_str!("../../../../scripts/ask.py"),
        if hosted { "api" } else { "local" },
        &url,
        &model,
    ]);
    if !hosted {
        cmd.env_remove("REPOWALK_API_KEY");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Install Python 3 to enable model requests.".to_string())?;
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    // Drain both pipes while polling cancellation. Waiting for exit before
    // reading can deadlock when a multibyte response fills the OS pipe.
    let out = std::thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).map(|_| text)
    });
    let err = std::thread::spawn(move || {
        let mut text = String::new();
        stderr.read_to_string(&mut text).map(|_| text)
    });
    let sent = child.stdin.take().unwrap().write_all(prompt.as_bytes());
    let start = std::time::Instant::now();
    let status = loop {
        if let Ok(Some(status)) = child.try_wait() {
            break status;
        }
        if cancelled.upgrade().is_none() || start.elapsed().as_secs() >= 95 || sent.is_err() {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Request cancelled, timed out or failed to start.".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    };
    let message = if status.success() { out } else { err }
        .join()
        .map_err(|_| "Model output worker stopped.")?
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(message.trim().into())
    } else {
        Err(message.trim().into())
    }
}

impl Assistant {
    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn visible(&self) -> bool {
        self.open
    }

    pub fn prepare(&mut self, c: &Catalog, idx: &Index, id: usize, v: &View) {
        self.open = true;
        if self.pending.is_some() {
            return;
        }
        let n = &c.nodes[id];
        self.label = if id == 0 {
            n.label.clone()
        } else {
            n.key.clone()
        };
        self.links.clear();
        let mut context = format!("Focus: {} ({} lines)\n", self.label, n.lines);
        if let Kind::Symbol(i) = n.kind {
            let s = &idx.symbols[i];
            context.push_str(&format!(
                "{:?} {} · lines {}–{}\n",
                s.kind, s.name, s.start_line, s.end_line
            ));
            self.links.push((s.file.clone(), s.start_line));
        }
        // No raw signatures, comments, excerpts or defaults in model context.
        for &i in n.children.iter().take(12) {
            let item = &c.nodes[i];
            context.push_str(&format!(
                "{}: {}\n",
                item.key,
                item.label.chars().take(120).collect::<String>()
            ));
        }
        let mut exact = 0;
        for &i in &v.evidence {
            let e = &idx.edges[i];
            let loc = c.location(idx, i);
            if e.confidence == repowalk_core::model::Confidence::Exact && loc.is_some() {
                exact += 1;
            }
            if context.len() > 12000 || self.links.len() >= 18 {
                continue;
            }
            let file = loc.map_or("unknown", |l| l.0);
            let line = if e.line == 0 {
                String::new()
            } else {
                format!(":{}", e.line)
            };
            if let Some((path, Some(line))) = loc {
                if !self.links.iter().any(|(p, l)| p == path && *l == line) {
                    self.links.push((path.to_owned(), line));
                }
            }
            context.push_str(&format!(
                "{file}{line} {:?} {} -> {} ({:?})\n",
                e.kind, e.caller, e.callee, e.confidence
            ));
        }
        let names = |items: &[(usize, usize)]| {
            items
                .iter()
                .take(3)
                .map(|&(i, _)| c.nodes[i].label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        self.summary=format!("{} lines · {} direct callers or importers · {} dependencies.\n{} exact static links, {} other links, {} incomplete endpoints. Runtime execution is unknown.",n.lines,v.incoming.len(),v.outgoing.len(),exact,v.evidence.len()-exact,v.incomplete);
        if !v.incoming.is_empty() {
            self.summary.push_str(&format!(
                "\nBefore changing this, check {}.",
                names(&v.incoming)
            ));
        }
        if !v.outgoing.is_empty() {
            self.summary.push_str(&format!(
                "\nTo follow the implementation, read {}.",
                names(&v.outgoing)
            ));
        }
        self.context = context.chars().take(4000).collect();
        self.question = "What is this responsible for, and what should I read next?".into();
        if self.models == [String::new(), String::new()] {
            self.models = [
                env::var("REPOWALK_LOCAL_MODEL").unwrap_or_else(|_| "qwen2.5-coder:3b".into()),
                env::var("REPOWALK_API_MODEL").unwrap_or_default(),
            ];
        }
        self.answer = None;
    }

    pub fn window(&mut self, ctx: &egui::Context) -> Option<(String, usize)> {
        let mut jump = None;
        if !self.open {
            return None;
        }
        let mut open = true;
        egui::Window::new("Ask AI")
            .open(&mut open)
            .default_width(540.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(&self.label).strong());
                ui.colored_label(t::info(),"Indexed facts and suggested reading · offline");
                ui.label(&self.summary);
                ui.horizontal_wrapped(|ui|{
                    for (file,line) in self.links.iter().take(5){
                        if ui.small_button(format!("{file}:{line}")).clicked(){jump=Some((file.clone(),*line));}
                    }
                });
                ui.separator();
                if let Some(rx) = &self.pending {
                    match rx.try_recv() {
                        Ok(answer) => {
                            self.answer = Some(answer);
                            self.pending = None;
                        }
                        Err(mpsc::TryRecvError::Empty) => {
                            ui.spinner();
                            ui.label("Waiting for model…");
                            if ui.button("Cancel request").clicked(){
                                self.pending=None;
                                self.cancel=None;
                                self.answer=Some(Err("Cancelled locally. The provider may already have received the request.".into()));
                            }
                            return;
                        }
                        Err(_) => {
                            self.pending = None;
                            self.answer = Some(Err("Model worker stopped.".into()));
                        }
                    }
                }
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.hosted, false, "Local model");
                    ui.selectable_value(&mut self.hosted, true, "Hosted API");
                });
                let url = if self.hosted {
                    env::var("REPOWALK_API_URL").unwrap_or_default()
                } else {
                    format!(
                        "http://127.0.0.1:{}/v1/chat/completions",
                        env::var("REPOWALK_LOCAL_PORT")
                            .ok()
                            .and_then(|s| s.parse::<u16>().ok())
                            .unwrap_or(11434)
                    )
                };
                if url.is_empty() {
                    ui.label("Set REPOWALK_API_URL and REPOWALK_API_KEY before starting the app.");
                } else {
                    ui.monospace(&url);
                }
                let model = &mut self.models[self.hosted as usize];
                ui.horizontal(|ui| {
                    ui.label("Model");
                    ui.text_edit_singleline(model);
                });
                ui.label("Review context before sending. Remove sensitive details.");
                egui::ScrollArea::vertical()
                    .id_salt("context")
                    .max_height(150.)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.context)
                                .code_editor()
                                .desired_width(f32::INFINITY),
                        );
                    });
                ui.horizontal_wrapped(|ui|{
                    ui.label("Question");
                    for (title,text) in [("Explain","What is this responsible for, and what should I read next?"),("Review a change","What might break if I change this? Name specific callers, checks and gaps in the evidence."),("Trace calls","Describe the call sequence supported by these links. Where does the evidence stop?")]{
                        if ui.small_button(title).clicked(){self.question=text.into();}
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.question)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                );
                let prompt = format!("{}\n\n{}", self.context, self.question);
                let len = prompt.chars().count();
                ui.horizontal(|ui| {
                    let enabled = !url.is_empty()
                        && !model.trim().is_empty()
                        && !self.question.trim().is_empty()
                        && len <= 6000;
                    let label = if self.hosted {
                        "Send to hosted API"
                    } else {
                        "Send to local model"
                    };
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        let hosted = self.hosted;
                        let model = model.clone();
                        let (tx, rx) = mpsc::channel();
                        self.pending = Some(rx);
                        self.answer = None;
                        let cancel=Arc::downgrade(self.cancel.insert(Arc::new(())));
                        let ctx = ctx.clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(run(hosted, url, model, prompt,cancel));
                            ctx.request_repaint();
                        });
                    }
                    ui.weak(format!("{len} / 6000 characters"));
                    if ui.button("Copy prompt").clicked() {
                        ctx.copy_text(format!("{}\n\n{}", self.context, self.question));
                    }
                });
                if let Some(result) = &self.answer {
                    ui.separator();
                    match result {
                        Ok(text) => {
                            ui.colored_label(
                                t::warning(),
                                "Generated explanation · verify against the source",
                            );
                            ui.label(text);
                            ui.horizontal_wrapped(|ui|{
                                for (file,line) in &self.links {
                                    let anchor=format!("{file}:{line}");
                                    if cited(text,&anchor) && ui.small_button(format!("Verify {anchor}")).clicked(){jump=Some((file.clone(),*line));}
                                }
                            });
                        }
                        Err(error) => {
                            ui.colored_label(t::danger(), error);
                        }
                    }
                }
            });
        self.open = open && jump.is_none();
        jump
    }
}

fn cited(text: &str, anchor: &str) -> bool {
    text.match_indices(anchor).any(|(i, _)| {
        let boundary = |c: char| !(c.is_alphanumeric() || "_-/.:".contains(c));
        text[..i].chars().next_back().is_none_or(boundary)
            && text[i + anchor.len()..]
                .chars()
                .next()
                .is_none_or(|c| boundary(c) || c == '.')
    })
}
#[cfg(test)]
mod tests {
    #[test]
    fn citations_match_only_complete_anchors() {
        assert!(super::cited("Read `src/a.py:4`.", "src/a.py:4"));
        for msg in [
            "src/a.py:42",
            "bad/src/a.py:4",
            "../src/a.py:4",
            "src/a.py:4x",
        ] {
            assert!(!super::cited(msg, "src/a.py:4"));
        }
    }
}
