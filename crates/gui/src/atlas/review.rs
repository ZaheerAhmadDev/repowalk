//! Explicit, local change review. Side-by-side facts are read from Git.
//! Navigation always opens the independently indexed working tree.
mod activity;
mod checklist;
mod project;
mod projects;
mod resume;
mod tour;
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
    checklist: checklist::Checklist,
    activity: activity::Panel,
    project: project::Project,
    timeline: projects::Timeline,
    pub(super) services: projects::Services,
    tour: tour::Tour,
    base: String,
    revision: String,
    mode: usize,
    loading: Option<Response<Comparison>>,
    snapshot: Option<Arc<Comparison>>,
    loading_detail: Option<Response<Detail>>,
    detail: Option<Result<Detail, String>>,
    current: usize,
    resume: resume::Resume,
    error: Option<String>,
    search: String,
    folder: String,
    map: bool,
    filtered: bool,
    hunk: Option<usize>,
    show_history: bool,
    line_scope: Option<(String, usize, u64)>,
    since_midnight: bool,
    importing: Option<Response<Option<(String, String)>>>,
    import_error: Option<String>,
    loading_history: Option<Response<Vec<changes::Commit>>>,
    history: Option<Result<Vec<changes::Commit>, String>>,
}

impl Review {
    pub(super) fn open_history(&mut self, since_midnight: bool) {
        self.line_scope = None;
        self.since_midnight = since_midnight;
        self.activity = Default::default();
        self.loading_history = None;
        self.history = None;
        self.show_history = true;
    }

    fn compare(&mut self, ui: &Ui, root: PathBuf) {
        let base = self.base.clone();
        let target = match self.mode {
            0 => Target::Worktree,
            1 => Target::Staged,
            _ => Target::Revision(self.revision.clone()),
        };
        if self.snapshot.is_some() {
            self.resume = resume::Resume::capture(self);
        }
        self.checklist.reset();
        self.snapshot = None;
        self.project = Default::default();
        self.detail = None;
        self.error = None;
        self.loading_detail = None;
        self.search.clear();
        self.folder.clear();
        self.loading = Some(job(ui, move || changes::compare(&root, &base, target)));
    }
    fn select(&mut self, ui: &Ui, root: PathBuf, i: usize) {
        let Some(c) = self.snapshot.clone() else {
            return;
        };
        self.resume = Default::default();
        self.current = i;
        self.hunk = None;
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

fn timeline(ui: &mut Ui, state: &mut Review, root: &std::path::Path) -> bool {
    if !state.show_history {
        return false;
    }
    if state.history.is_none() && state.loading_history.is_none() {
        let dir = root.to_owned();
        let since = state.since_midnight;
        let scope = state.line_scope.clone();
        state.loading_history = Some(job(ui, move || match scope {
            Some((path, line, stamp)) => changes::line_history(&dir, &path, line, stamp),
            None => changes::recent_history(&dir, since),
        }));
    }
    if let Some(result) = poll(&mut state.loading_history) {
        state.history = Some(result);
    }
    let mut compare = false;
    egui::Window::new("Local history · latest 100 commits")
        .open(&mut state.show_history)
        .default_width(640.)
        .show(ui.ctx(), |ui| match &state.history {
            None => {
                ui.spinner();
            }
            Some(Err(e)) => {
                ui.weak(e);
            }
            Some(Ok(items)) => {
                if let Some((path, line, _)) = &state.line_scope {
                    ui.strong(format!("{path} · L{line} at HEAD"));
                    ui.weak(format!("{} commits returned by Git line history. From and To compare the entire project.",items.len()));
                }
                if state.since_midnight {ui.strong("Commits since local midnight");ui.weak("Uncommitted work has no commit time. Review it separately under Working tree.");}
                if state.line_scope.is_none() { if let Some(first)=items.first(){state.activity.show(ui,root,&first.id,state.since_midnight);} }
                if items.is_empty(){ui.weak("No matching commits.");}
                else {ui.weak("Select a baseline or target to compare commits affecting this project.");}
                ScrollArea::vertical().max_height(390.).show_rows(
                    ui,
                    t::row_height(),
                    items.len(),
                    |ui, range| {
                        for c in &items[range] {
                            ui.horizontal(|ui| {
                                if ui.small_button("From").clicked() {
                                    state.base = c.id.clone();
                                    compare = true;
                                }
                                if ui.small_button("To").clicked() {
                                    state.revision = c.id.clone();
                                    state.mode = 2;
                                    compare = true;
                                }
                                ui.monospace(format!("{}   {}", c.date, &c.id[..9]));
                                ui.add(egui::Label::new(&c.subject).truncate())
                                    .on_hover_text(&c.subject);
                            });
                        }
                    },
                );
            }
        });
    if compare {
        state.show_history = false;
    }
    compare
}

fn tag_color(ui: &Ui, status: char) -> (&'static str, egui::Color32) {
    match status {
        '+' => ("Added", t::success()),
        '-' => ("Removed", t::danger()),
        '~' => ("Modified", t::warning()),
        '?' => (
            "Related",
            if ui.visuals().dark_mode {
                egui::Color32::from_rgb(203, 164, 255)
            } else {
                egui::Color32::from_rgb(105, 49, 162)
            },
        ),
        _ => ("Same", t::text_secondary()),
    }
}

fn structure(ui: &mut Ui, d: &Detail, filtered: bool) {
    ui.weak("Static names in this file. Related calls share a name with a changed definition. No runtime or cross-file resolution.");
    let rows: Vec<_> = d
        .map
        .iter()
        .filter(|r| !filtered || r.status != ' ')
        .collect();
    if rows.is_empty() {
        ui.weak("No matching structure. Check the source diff.");
        return;
    }
    ui.columns(2, |cols| {
        cols[0].strong("Before");
        cols[1].strong("After");
    });
    ScrollArea::vertical()
        .id_salt("structural-map")
        .max_height(390.)
        .show_rows(ui, t::row_height() + 3., rows.len(), |ui, range| {
            for row in &rows[range] {
                let (label, ink) = tag_color(ui, row.status);
                ui.columns(2, |cols| {
                    for (col, sites) in cols.iter_mut().zip([&row.before, &row.after]) {
                        if sites.is_empty() {
                            col.weak("—");
                            continue;
                        }
                        let position = match sites[..] {
                            [0] => String::new(),
                            [n] => format!("L{n}   "),
                            _ => format!("{} sites   ", sites.len()),
                        };
                        let text = format!(" {label}    {}    {position}{}", row.kind, row.name);
                        let hint = format!(
                            "{}   {}\nSource lines (0 = unavailable)   {:?}",
                            row.kind, row.name, sites
                        );
                        col.add(
                            egui::Button::new(RichText::new(text).color(ink))
                                .fill(ink.gamma_multiply(0.09))
                                .stroke(egui::Stroke::NONE)
                                .sense(egui::Sense::hover())
                                .truncate()
                                .min_size(egui::vec2(col.available_width(), t::row_height())),
                        )
                        .on_hover_text(hint);
                    }
                });
            }
        });
}

pub(super) fn ui(ui: &mut Ui, app: &mut App) {
    let Some(root) = app.repo.clone() else {
        return;
    };
    let depth = app.workspace.depth();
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
    if let Some(result) = poll(&mut state.importing) {
        match result {
            Ok(Some((base, head))) => {
                state.base = base;
                state.revision = head;
                state.mode = 2;
                refresh = true;
            }
            Ok(None) => {}
            Err(e) => state.import_error = Some(e),
        }
    }
    if let Some(idx) = &app.index {
        ui.horizontal_wrapped(|ui| app.atlas.runtime_controls(ui, idx));
    }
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
        if ui
            .add_enabled(state.importing.is_none(), egui::Button::new("Import PR"))
            .on_hover_text(
                "Choose a GitHub pull request JSON file. Both commits must already exist locally.",
            )
            .clicked()
        {
            state.import_error = None;
            state.importing = Some(job(ui, || {
                rfd::FileDialog::new()
                    .set_title("Compare a local GitHub pull request export")
                    .add_filter("GitHub JSON", &["json"])
                    .pick_file()
                    .map(|path| changes::pull_request::import(&path))
                    .transpose()
            }));
        }
        if ui.button("History").clicked() {
            state.open_history(false);
        }
        if let Some(anchor) = app.reader.position.anchor.as_ref() {
            let line = app.reader.position.line;
            let current = app.open_file.as_ref() == Some(&anchor.path);
            if current
                && ui
                    .button("Line history")
                    .on_hover_text(format!("{} · L{line} at HEAD", anchor.path))
                    .clicked()
            {
                state.open_history(false);
                state.line_scope = Some((anchor.path.clone(), line, anchor.version));
            }
        }
        if ui.button("Today").clicked() {
            state.open_history(true);
        }
        if let Some((base, target)) = state.timeline.show(ui, &root) {
            state.base = base;
            state.revision = target;
            state.mode = 2;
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
    if let Some(error) = &state.import_error {
        let mut dismiss = false;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(t::warning(), format!("PR import failed · {error}"));
            dismiss = ui.small_button("Dismiss").clicked();
        });
        if dismiss {
            state.import_error = None;
        }
    }
    if timeline(ui, state, &root) || refresh {
        state.compare(ui, root.clone());
    }
    if let Some(result) = poll(&mut state.loading) {
        match result {
            Ok(data) => {
                let any = !data.changes.is_empty();
                state.tour = tour::Tour::build(&data);
                state.snapshot = Some(Arc::new(data));
                if any {
                    let saved = std::mem::take(&mut state.resume);
                    let index = saved.resolve(state.snapshot.as_ref().unwrap());
                    state.select(ui, root.clone(), index.unwrap_or(0));
                    if index.is_some() {
                        state.resume = saved;
                    }
                } else {
                    state.resume = Default::default();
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
        if let Some(i) = state.project.show(ui, &c, &root) {
            state.folder.clear();
            state.tour.clear();
            state.search.clear();
            state.map = false;
            state.select(ui, root.clone(), i);
        }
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
    use super::workspace::Depth;
    match depth {
        Depth::Understand => {
            ui.weak("Start with a changed file. Green lines were added and red lines were removed. Check what can now happen, then look for tests. Unsaved edits are excluded.");
        }
        Depth::Develop => {
            ui.weak("Compare refreshes disk changes. Unsaved editor buffers are excluded. Map links refer to the current project index.");
        }
        Depth::Inspect => {
            ui.monospace(format!("Base {} · Target {:?}", c.base, c.target));
            ui.weak("Exact comparison endpoints. Unsaved buffers excluded. Project map links refer to the current index, which may differ from both snapshots.");
        }
    }
    ui.separator();
    let mut jump = None;
    let mut open_line = None;
    if !c.changes.is_empty() {
        if let Some(detail) = poll(&mut state.loading_detail) {
            let saved = std::mem::take(&mut state.resume);
            state.hunk = detail.as_ref().ok().and_then(|d| saved.restore(&d.patch));
            state.detail = Some(detail);
        }
        if let Some(index) = state.checklist.show(ui, &root, &c) {
            state.tour.clear();
            state.search.clear();
            state.folder.clear();
            state.map = false;
            state.select(ui, root.clone(), index);
        }
        let mut choose = None;
        ui.horizontal_wrapped(|ui| {
            if state.tour.controls(ui) {
                state.search.clear();
                state.folder.clear();
                if let Some(rows) = state.tour.rows() {
                    state.select(ui, root.clone(), rows[0]);
                }
            }
            if state.tour.rows().is_some() {
                return;
            }
            ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .hint_text("Filter paths")
                    .desired_width(180.),
            );
            if ui.small_button("All files").clicked() {
                state.search.clear();
                state.folder.clear();
            }
            let path = &c.changes[state.current].path;
            if let Some((folder, _)) = path.split_once('/') {
                let prefix = format!("{folder}/");
                if ui.small_button(format!("Only {prefix}")).clicked() {
                    state.folder = prefix;
                }
            }
        });
        let matches = |path: &str| path.starts_with(&state.folder) && path.contains(&state.search);
        let rows: Vec<_> = if let Some(group) = state.tour.rows() {
            group.iter().map(|&i| (i, &c.changes[i])).collect()
        } else {
            c.changes
                .iter()
                .enumerate()
                .filter(|(_, ch)| matches(&ch.path))
                .collect()
        };
        if rows.is_empty() {
            ui.weak("No matching paths.");
            return;
        }
        if !matches(&c.changes[state.current].path) {
            state.select(ui, root.clone(), rows[0].0);
        }
        let position = rows.partition_point(|(i, _)| *i < state.current);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(position > 0, egui::Button::new("Previous file"))
                .clicked()
            {
                choose = Some(rows[position - 1].0);
            }
            ui.label(format!("File {} of {}", position + 1, rows.len()));
            if ui
                .add_enabled(position + 1 < rows.len(), egui::Button::new("Next file"))
                .clicked()
            {
                choose = Some(rows[position + 1].0);
            }
        });
        let ch = &c.changes[state.current];
        if state.tour.rows().is_some() {
            ui.colored_label(t::info(), tour::question(&ch.path, ch.status));
        }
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
                    for row in d
                        .map
                        .iter()
                        .filter(|r| {
                            r.kind == "Definition"
                                && r.after.len() > 1
                                && r.after.len() > r.before.len()
                        })
                        .take(4)
                    {
                        ui.colored_label(t::warning(),format!("Possible duplicate   {}   ·   lines {:?}",row.name,row.after)).on_hover_text("This name occurs more often than before. Check for valid overloads or shared names in different scopes.");
                    }
                    for (label, items) in [
                        ("Symbol changes", &d.symbols),
                        ("Import changes", &d.dependencies),
                        ("Direct package changes", &d.packages),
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
                    if d.symbols.is_empty() && d.dependencies.is_empty() && d.packages.is_empty() {
                        ui.weak("No structural changes detected. Check the diff for other edits.");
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
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut state.map, false, "Source diff");
                ui.selectable_value(&mut state.map, true, "Before / after");
                if state.map {
                    ui.checkbox(&mut state.filtered, "Changes and related calls only");
                }
            });
            let path = &c.changes[state.current].path;
            let runtime = &app.atlas.runtime;
            if let Some(coverage) = &runtime.coverage {
                ui.collapsing("Recorded coverage of added lines", |ui| {
                    let Some(added) = &d.added_lines else {
                        ui.weak("No single-file patch available.");
                        return;
                    };
                    let Some(report) = changes::hits::evidence(
                        &c.target,
                        path,
                        added,
                        coverage,
                        &runtime.coverage_revision,
                    ) else {
                        ui.weak("Compare a commit matching the full revision supplied with LCOV.");
                        return;
                    };
                    ui.label(format!(
                        "{} hit · {} measured zero · {} unmeasured",
                        report.hit, report.zero, report.unknown
                    ));
                    let b = report.branches;
                    if b.total() == 0 {
                        ui.weak("No branch records for the added lines. A line hit alone cannot establish branch coverage.");
                    } else {
                        ui.label(format!("Reported branches · {} taken · {} zero · {} block unreached",b.taken,b.zero,b.block_unreached));
                        if !report.missing_branch_lines.is_empty() {
                            let lines = report.missing_branch_lines.iter().take(12).map(|line| format!("L{line}")).collect::<Vec<_>>().join(", ");
                            ui.weak(format!("Check untaken outcomes · {lines}{}", if report.missing_branch_lines.len()>12 {" …"} else {""}));
                        }
                    }
                    let mut records = report.records.values().flatten();
                    ScrollArea::vertical()
                        .id_salt("review-hits")
                        .max_height(150.)
                        .show(ui, |ui| {
                            for m in records.by_ref().take(100) {
                                let test = m.test.as_deref().unwrap_or("Unnamed test");
                                ui.monospace(format!("L{} · {} hits · {test}", m.line, m.hits));
                            }
                            if records.next().is_some() {
                                ui.weak("First 100 measurements shown.");
                            }
                        });
                });
            }
            if !d.effects.is_empty() {
                egui::CollapsingHeader::new(format!("Review {} effect changes", d.effects.len())).default_open(true).show(ui,|ui|{
                    ui.weak("Static comparison · up to 500 functions and effects per version. Duplicate statements are omitted. Links open current indexed source.");
                    ScrollArea::vertical().id_salt("review-effects").max_height(188.).show(ui,|ui|{
                        for effect in &d.effects{
                            ui.monospace(&effect.title);
                            ui.columns(2,|cols|{
                                cols[0].colored_label(t::warning(),format!("Before   {}",effect.previous));
                                cols[1].colored_label(t::success(),format!("After   {}",effect.current));
                            });
                            if let Some(line)=effect.after.filter(|_|matches!(c.target,Target::Worktree)&&app.atlas.catalog.ids.contains_key(path)){
                                if ui.small_button(format!("Inspect L{line}")).clicked(){open_line=Some((path.clone(),line))}
                            }
                            ui.separator();
                        }
                    });
                });
            }
            if state.map {
                structure(ui, d, state.filtered);
            } else {
                let starts: Vec<_> = d
                    .patch
                    .iter()
                    .enumerate()
                    .filter_map(|(i, s)| s.starts_with("@@ ").then_some(i))
                    .collect();
                if starts.len() > 1 {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut state.hunk, None, "All hunks");
                        let n = state.hunk.unwrap_or(0);
                        if ui
                            .add_enabled(n > 0, egui::Button::new("Previous hunk"))
                            .clicked()
                        {
                            state.hunk = Some(n - 1)
                        }
                        if let Some(i) = state.hunk {
                            ui.label(format!("{} / {}", i + 1, starts.len()));
                        }
                        if ui
                            .add_enabled(
                                state.hunk.is_none() || n + 1 < starts.len(),
                                egui::Button::new(if state.hunk.is_none() {
                                    "First hunk"
                                } else {
                                    "Next hunk"
                                }),
                            )
                            .clicked()
                        {
                            state.hunk = Some(state.hunk.map_or(0, |i| i + 1));
                        }
                    });
                }
                let patch = state
                    .hunk
                    .filter(|&i| i < starts.len())
                    .map_or(d.patch.as_slice(), |i| {
                        &d.patch[starts[i]..starts.get(i + 1).copied().unwrap_or(d.patch.len())]
                    });
                ScrollArea::both()
                    .id_salt(("diff", state.current, state.hunk))
                    .max_height(420.)
                    .show_rows(ui, 18., patch.len(), |ui, range| {
                        for line in &patch[range] {
                            let ink = match line.chars().next() {
                                Some('+' | '-') => color(line.chars().next().unwrap()),
                                Some('@') => t::info(),
                                _ => t::text_secondary(),
                            };
                            ui.add(
                                egui::Label::new(RichText::new(line).monospace().color(ink))
                                    .extend(),
                            );
                        }
                    });
            }
        }
    } else {
        ui.label("No changes in this comparison.");
    }
    if let Some((file, line)) = open_line {
        app.select(crate::app::Selection::File(file));
        app.set_mode(crate::app::Mode::Text);
        app.jump_line = Some(line);
    }
    if let Some(id) = mark {
        app.workspace.mark(id);
    }
    if let Some(id) = jump {
        super::workspace::jump(app, id);
        app.atlas.filter = Default::default();
        app.atlas.section = 4;
    }
}
