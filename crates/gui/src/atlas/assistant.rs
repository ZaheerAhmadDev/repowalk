//! Explicit, one-shot inference. The worker has no ability to edit the index.
//! No API key in GUI state, prompts, arguments or the saved session.
use super::{Catalog, Index, Kind, View};
use crate::theme as t;
use eframe::egui;
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
    sync::mpsc,
};

type Answer = Result<String, String>;
#[derive(Default)]
pub struct Assistant {
    open: bool,
    hosted: bool,
    models: [String; 2],
    context: String,
    question: String,
    label: String,
    answer: Option<Answer>,
    pending: Option<mpsc::Receiver<Answer>>,
}

fn run(hosted: bool, url: String, model: String, prompt: String) -> Answer {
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
    let sent = child.stdin.take().unwrap().write_all(prompt.as_bytes());
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().into());
    }
    sent.map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().into())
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
        let mut context = format!("Focus: {} ({} lines)\n", self.label, n.lines);
        if let Kind::Symbol(i) = n.kind {
            let s = &idx.symbols[i];
            context.push_str(&format!(
                "{}\n{}\n",
                s.signature,
                s.doc.chars().take(400).collect::<String>()
            ));
        }
        for &i in n.children.iter().take(12) {
            let item = &c.nodes[i];
            let text = match item.kind {
                Kind::Symbol(s) => &idx.symbols[s].signature,
                _ => &item.label,
            };
            context.push_str(&format!(
                "{}: {}\n",
                item.key,
                text.chars().take(120).collect::<String>()
            ));
        }
        for &i in v.evidence.iter().take(18) {
            let e = &idx.edges[i];
            let file = c.location(idx, i).map_or("unknown", |l| l.0);
            let line = if e.line == 0 {
                String::new()
            } else {
                format!(":{}", e.line)
            };
            context.push_str(&format!(
                "{file}{line} {:?} {} -> {} ({:?})\n",
                e.kind, e.caller, e.callee, e.confidence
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

    pub fn window(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let mut open = true;
        egui::Window::new("Ask AI")
            .open(&mut open)
            .default_width(540.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(&self.label).strong());
                if let Some(rx) = &self.pending {
                    match rx.try_recv() {
                        Ok(answer) => {
                            self.answer = Some(answer);
                            self.pending = None;
                        }
                        Err(mpsc::TryRecvError::Empty) => {
                            ui.spinner();
                            ui.label("Waiting for model…");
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
                        let ctx = ctx.clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(run(hosted, url, model, prompt));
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
                        }
                        Err(error) => {
                            ui.colored_label(t::danger(), error);
                        }
                    }
                }
            });
        self.open = open;
    }
}
