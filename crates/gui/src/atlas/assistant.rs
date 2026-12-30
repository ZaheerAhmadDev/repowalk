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
    focus: Option<usize>,
    related: String,
    revision: String,
    #[cfg(test)]
    pub sends: usize,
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

    pub fn prepare_source(&mut self, draft: crate::text::reader::Draft) {
        self.open = true;
        if self.pending.is_some() {
            return;
        }
        self.focus = None;
        self.answer = None;
        self.related.clear();
        self.revision = draft.revision;
        self.label = format!("{} · line {}", draft.file, draft.lines[0]);
        self.context = draft.context;
        self.summary = draft.summary;
        self.links = draft
            .lines
            .into_iter()
            .map(|line| (draft.file.clone(), line))
            .collect();
        self.question="Explain the selection briefly. Cite the supplied file:line locations. Keep inferred behavior separate from observations and identify missing evidence.".into();
        self.default_models();
    }

    pub fn prepare(&mut self, c: &Catalog, idx: &Index, id: usize, v: &View) {
        self.open = true;
        if self.pending.is_some() {
            return;
        }
        self.focus = Some(id);
        self.revision = c.head.as_deref().map_or_else(
            || "Local index · Git revision unknown".to_string(),
            |head| format!("Local index · HEAD {} · disk edits may differ", &head[..10]),
        );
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

        for &i in &v.evidence {
            let e = &idx.edges[i];
            let loc = c.location(idx, i);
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
        self.summary=format!("Indexed · {} lines, {} incoming and {} outgoing neighbors. Exact static links {}.\nInferred · {} name matches.\nUnknown · {} incomplete links. Execution and design intent are unverified.",n.lines,v.incoming.len(),v.outgoing.len(),v.exact,v.evidence.len()-v.exact-v.incomplete,v.incomplete);
        self.related.clear();
        for (direction, items) in [("Caller", &v.incoming), ("Dependency", &v.outgoing)] {
            for &(other, count) in items.iter().take(4) {
                let node = &c.nodes[other];
                let path = &c.nodes[c.file(other)].key;
                let names = c.nodes[c.file(other)]
                    .children
                    .iter()
                    .take(5)
                    .map(|&i| c.nodes[i].label.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                self.related.push_str(&format!(
                    "\n{direction} · {path} · {} · {count} links · definitions {names}",
                    node.label
                ));
            }
        }
        self.related = self.related.chars().take(1400).collect();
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
        self.answer = None;
        self.default_models();
    }
    fn default_models(&mut self) {
        if self.models == [String::new(), String::new()] {
            self.models = [
                env::var("REPOWALK_LOCAL_MODEL").unwrap_or_else(|_| "qwen2.5-coder:3b".into()),
                env::var("REPOWALK_API_MODEL").unwrap_or_default(),
            ];
        }
    }

    /// Keep the draft and its evidence pinned until explicitly replaced.
    pub fn panel(
        &mut self,
        ui: &mut egui::Ui,
        c: &Catalog,
        idx: &Index,
        id: usize,
        v: &View,
    ) -> Option<(String, usize)> {
        if self.open {
            ui.weak("Close the floating assistant to resume here.");
            return None;
        }
        if self.focus.is_none() {
            self.prepare(c, idx, id, v);
            self.open = false;
        }
        let mut jump = None;
        egui::ScrollArea::vertical()
            .id_salt("pinned-answer")
            .show(ui, |ui| {
                if self.focus != Some(id) {
                    ui.colored_label(t::warning(), "Draft pinned to the previous selection.");
                }
                if ui
                    .add_enabled(
                        self.pending.is_none(),
                        egui::Button::new("Replace with current selection"),
                    )
                    .on_hover_text("Replace the draft and response using current map filters")
                    .clicked()
                {
                    self.prepare(c, idx, id, v);
                    self.open = false;
                }
                jump = self.body(ui);
            });
        jump
    }

    fn body(&mut self, ui: &mut egui::Ui) -> Option<(String, usize)> {
        let ctx = ui.ctx().clone();
        let mut jump = None;
        ui.label(egui::RichText::new(&self.label).strong());
        ui.colored_label(t::info(), "Indexed facts and suggested reading · offline");
        ui.weak(&self.revision);
        ui.label(&self.summary);
        ui.horizontal_wrapped(|ui| {
            for (file, line) in self.links.iter().take(5) {
                if ui.small_button(format!("{file}:{line}")).clicked() {
                    jump = Some((file.clone(), *line));
                }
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
                    if ui.button("Cancel request").clicked() {
                        self.pending = None;
                        self.cancel = None;
                        self.answer=Some(Err("Cancelled locally. The provider may already have received the request.".into()));
                    }
                    return None;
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
            env::var("REPOWALK_API_URL")
                .ok()
                .filter(|u| valid_endpoint(u))
                .unwrap_or_default()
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
        if self.hosted
            && !self.related.is_empty()
            && ui
                .button("Append neighboring definitions")
                .on_hover_text("Adds names only to the editable preview. Nothing is sent.")
                .clicked()
        {
            self.context.push_str(&std::mem::take(&mut self.related));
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
                    for (title,text) in [("Teach","Explain each step for a newcomer and define unfamiliar syntax. Cite file:line."),("Explain","What is this responsible for, and what should I read next?"),("Review a change","What might break if I change this? Name specific callers, checks and gaps in the evidence."),("Trace calls","Describe the call sequence supported by these links. Where does the evidence stop?")]{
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
                #[cfg(test)]
                {
                    self.sends += 1;
                }
                let hosted = self.hosted;
                let model = model.clone();
                let (tx, rx) = mpsc::channel();
                self.pending = Some(rx);
                self.answer = None;
                let cancel = Arc::downgrade(self.cancel.insert(Arc::new(())));
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(run(hosted, url, model, prompt, cancel));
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
                    ui.horizontal_wrapped(|ui| {
                        for (file, line) in &self.links {
                            let anchor = format!("{file}:{line}");
                            if cited(text, &anchor)
                                && ui.small_button(format!("Verify {anchor}")).clicked()
                            {
                                jump = Some((file.clone(), *line));
                            }
                        }
                    });
                }
                Err(error) => {
                    ui.colored_label(t::danger(), error);
                }
            }
        }
        jump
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
                jump = self.body(ui);
            });
        self.open = open && jump.is_none();
        jump
    }
}

fn valid_endpoint(url: &str) -> bool {
    url.strip_prefix("https://").is_some_and(|s| {
        !s.is_empty()
            && !s.starts_with('/')
            && !s.contains(['@', '?', '#'])
            && !s.contains(char::is_whitespace)
    })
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
    fn endpoints_with_embedded_credentials_are_never_previewed() {
        assert!(super::valid_endpoint("https://example.invalid/local"));
        for s in [
            "http://host",
            "https://user@host",
            "https://host/path?key=value",
            "https://host/#key",
            "https:///path",
        ] {
            assert!(!super::valid_endpoint(s));
        }
    }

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
