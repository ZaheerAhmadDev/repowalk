//! Explicit, local change review. Side-by-side facts are read from Git.
//! Navigation always opens the independently indexed working tree.
use super::{t, App};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::changes::{self, Comparison, Detail, Target};
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
};

type Response<T> = mpsc::Receiver<Result<T, String>>;
fn job<T: Send + 'static>(
    ui: &Ui,
    run: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Response<T> {
    let (tx, rx) = mpsc::channel();
    let ctx = ui.ctx().clone();
    std::thread::spawn(move || {
        let _ = tx.send(run().map_err(|e| format!("{e:#}")));
        ctx.request_repaint();
    });
    rx
}
fn poll<T>(rx: &mut Option<Response<T>>) -> Option<Result<T, String>> {
    let data = match rx.as_ref()?.try_recv() {
        Ok(result) => result,
        Err(mpsc::TryRecvError::Empty) => return None,
        Err(_) => Err("The local comparison stopped early.".to_owned()),
    };
    *rx = None;
    Some(data)
}

#[derive(Default)]
pub(super) struct Review {
    base: String,
    revision: String,
    mode: usize,
    loading: Option<Response<Comparison>>,
    snapshot: Option<Arc<Comparison>>,
    loading_detail: Option<Response<Detail>>,
    detail: Option<Result<Detail, String>>,
    current: usize,
    error: Option<String>,
    search: String,
}

impl Review {
    fn compare(&mut self, ui: &Ui, root: PathBuf) {
        let base = self.base.clone();
        let target = match self.mode {
            0 => Target::Worktree,
            1 => Target::Staged,
            _ => Target::Revision(self.revision.clone()),
        };
        self.snapshot = None;
        self.detail = None;
        self.error = None;
        self.loading_detail = None;
        self.search.clear();
        self.loading = Some(job(ui, move || changes::compare(&root, &base, target)));
    }
    fn select(&mut self, ui: &Ui, root: PathBuf, i: usize) {
        let Some(c) = self.snapshot.clone() else {
            return;
        };
        self.current = i;
        self.detail = None;
        self.loading_detail = Some(job(ui, move || c.detail(&root, i)));
    }
}
fn color(status: char) -> egui::Color32 {
    match status {
        'A' | '+' | '?' => t::success(),
        'D' | '-' => t::danger(),
        'M' | '~' => t::warning(),
        _ => t::info(),
    }
}
fn tag(status: char) -> &'static str {
    match status {
        'A' => "Added",
        '?' => "Untracked",
        'D' => "Deleted",
        'M' => "Modified",
        'R' => "Renamed",
        'T' => "Type changed",
        'U' => "Conflict",
        _ => "Changed",
    }
}

pub(super) fn ui(ui: &mut Ui, app: &mut App) {
    let Some(root) = app.repo.clone() else {
        return;
    };
    let baseline = app.workspace.reviewed();
    let state = &mut app.workspace.review;
    let initial = state.loading.is_none() && state.snapshot.is_none() && state.error.is_none();
    if initial {
        state.base = "HEAD".into();
        state.revision = "HEAD".into();
    }
    let mut refresh = initial;
    let mut mark = None;
    ui.heading("Review changes");
    ui.horizontal_wrapped(|ui| {
        ui.label("From");
        ui.add(egui::TextEdit::singleline(&mut state.base).desired_width(120.));
        ui.label("to");
        for (i, name) in ["Working tree", "Staged", "Commit or branch"]
            .iter()
            .enumerate()
        {
            if ui.selectable_value(&mut state.mode, i, *name).changed() {
                refresh = i != 2;
            }
        }
        if state.mode == 2 {
            ui.add(egui::TextEdit::singleline(&mut state.revision).desired_width(120.));
        }
        if ui.button("Compare").clicked() {
            refresh = true;
        }
        if let Some(id) = baseline {
            if ui.button("Since review").on_hover_text(&id).clicked() {
                state.base = id;
                state.mode = 0;
                refresh = true;
            }
        }
    });
    if refresh {
        state.compare(ui, root.clone());
    }
    if let Some(result) = poll(&mut state.loading) {
        match result {
            Ok(data) => {
                let any = !data.changes.is_empty();
                state.snapshot = Some(Arc::new(data));
                if any {
                    state.select(ui, root.clone(), 0);
                }
            }
            Err(err) => state.error = Some(err),
        }
    }
    if let Some(e) = &state.error {
        ui.colored_label(t::warning(), e);
        return;
    }
    let Some(c) = state.snapshot.clone() else {
        ui.spinner();
        return;
    };
    let to = match &c.target {
        Target::Revision(id) => &id[..10],
        Target::Worktree => "disk + untracked",
        Target::Staged => "index (staged)",
    };
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!(
            "{}  to  {to}     /     {} changed files",
            &c.base[..10],
            c.changes.len()
        ));
        if let Some(head) = &c.head {
            if ui
                .small_button(format!("Remember HEAD {}", &head[..8]))
                .on_hover_text(
                    "Keep this commit as your last reviewed baseline. Local edits are excluded.",
                )
                .clicked()
            {
                mark = Some(head.clone());
            }
        }
    });
    ui.weak("Compare refreshes disk changes. Unsaved editor buffers are excluded. Map links refer to the current project index.");
    ui.separator();
    let mut jump = None;
    if !c.changes.is_empty() {
        if let Some(detail) = poll(&mut state.loading_detail) {
            state.detail = Some(detail);
        }
        let mut choose = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(state.current > 0, egui::Button::new("Previous file"))
                .clicked()
            {
                choose = state.current.checked_sub(1);
            }
            ui.label(format!("{} of {}", state.current + 1, c.changes.len()));
            if ui
                .add_enabled(
                    state.current + 1 < c.changes.len(),
                    egui::Button::new("Next file"),
                )
                .clicked()
            {
                choose = Some(state.current + 1);
            }
            ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .hint_text("Filter paths")
                    .desired_width(180.),
            );
        });
        let ch = &c.changes[state.current];
        let rows: Vec<_> = c
            .changes
            .iter()
            .enumerate()
            .filter(|(_, ch)| ch.path.contains(&state.search))
            .collect();
        let mut list = |ui: &mut Ui| {
            ScrollArea::vertical()
                .id_salt("changes-list")
                .max_height(290.)
                .show_rows(ui, t::row_height(), rows.len(), |ui, range| {
                    for j in range {
                        let (i, ch) = rows[j];
                        let label = RichText::new(format!(
                            "{}    {}",
                            tag(ch.status),
                            ch.path.escape_debug()
                        ))
                        .color(color(ch.status));
                        if ui
                            .add(
                                egui::Button::selectable(i == state.current, label)
                                    .truncate()
                                    .min_size(egui::vec2(ui.available_width(), t::row_height())),
                            )
                            .on_hover_text(&ch.path)
                            .clicked()
                        {
                            choose = Some(i);
                        }
                    }
                });
        };
        let mut details = |ui: &mut Ui| {
            ui.label(
                RichText::new(ch.path.escape_debug().to_string())
                    .strong()
                    .size(17.),
            );
            if let Some(old) = &ch.previous {
                ui.weak(format!("Previously {}", old.escape_debug()));
            }
            if let Some(&id) = app.atlas.catalog.ids.get(&ch.path) {
                if ui.button("Explore file impact").clicked() {
                    jump = Some(id);
                }
            }
            match &state.detail {
                None => {
                    ui.spinner();
                }
                Some(Err(e)) => {
                    ui.colored_label(t::warning(), e);
                }
                Some(Ok(d)) => {
                    for (label, items) in [
                        ("Symbol changes", &d.symbols),
                        ("Import changes", &d.dependencies),
                    ] {
                        if items.is_empty() {
                            continue;
                        }
                        ui.strong(format!("{label}   {}", items.len()));
                        ui.horizontal_wrapped(|ui| {
                            for (kind, name) in items.iter().take(16) {
                                ui.colored_label(color(*kind), format!("{kind} {name}"));
                            }
                            if items.len() > 16 {
                                ui.weak(format!("and {} more in the diff", items.len() - 16));
                            }
                        });
                    }
                    if d.symbols.is_empty() && d.dependencies.is_empty() {
                        ui.weak(
                            "No symbol or import changes detected. Check the diff for other edits.",
                        );
                    }
                }
            }
        };
        if ui.available_width() > 860. {
            ui.columns(2, |cols| {
                list(&mut cols[0]);
                details(&mut cols[1]);
            });
        } else {
            details(ui);
            list(ui);
        }
        if let Some(i) = choose {
            state.select(ui, root, i);
        }
        if let Some(Ok(d)) = &state.detail {
            ui.separator();
            ui.strong("Source diff");
            ScrollArea::both()
                .id_salt(("diff", state.current))
                .max_height(420.)
                .show_rows(ui, 18., d.patch.len(), |ui, range| {
                    for line in &d.patch[range] {
                        let ink = match line.chars().next() {
                            Some('+' | '-') => color(line.chars().next().unwrap()),
                            Some('@') => t::info(),
                            _ => t::text_secondary(),
                        };
                        ui.add(
                            egui::Label::new(RichText::new(line).monospace().color(ink)).extend(),
                        );
                    }
                });
        }
    } else {
        ui.label("No changes in this comparison.");
    }
    if let Some(id) = mark {
        app.workspace.mark(id);
    }
    if let Some(id) = jump {
        super::workspace::jump(app, id);
        app.atlas.section = 4;
    }
}
