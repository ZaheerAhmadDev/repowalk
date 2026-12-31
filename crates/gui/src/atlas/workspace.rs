//! Project-level destinations, separate from the active document and its lenses.
use super::{canvas, name, t, App, Catalog, Filter, Kind, Mode};
use crate::text::reader::trail::Mark;
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::model::{EdgeKind, Index};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub mod history;
pub mod selection;
const STORAGE: &str = "workspace-v1";
#[derive(Default, Clone, Copy, PartialEq, Debug, Eq, Serialize, Deserialize)]
pub enum Page {
    Overview,
    #[default]
    Explore,
    Changes,
    Health,
    Saved,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Depth {
    Understand,
    #[default]
    Develop,
    Inspect,
}

impl Depth {
    fn name(self) -> &'static str {
        match self {
            Self::Understand => "Understand",
            Self::Develop => "Develop",
            Self::Inspect => "Inspect",
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct Journal {
    #[serde(default)]
    depth: Depth,
    #[serde(default)]
    feature_groups: BTreeMap<String, String>,
    #[serde(default)]
    stops: Vec<Mark>,
    #[serde(default)]
    last_read: Option<Mark>,
    #[serde(default)]
    reviewed: Option<String>,
    #[serde(default)]
    layout: Option<Layout>,
    maps: Vec<Bookmark>,
    visited: BTreeSet<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Layout {
    page: Page,
    inspector: bool,
    map: Bookmark,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Bookmark {
    path: String,
    symbol: Option<String>,
    folder: bool,
    kind: Option<EdgeKind>,
    exact: bool,
    #[serde(default)]
    grouped: bool,
    #[serde(default)]
    drill: bool,
    #[serde(default)]
    camera: canvas::Camera,
    #[serde(default)]
    section: usize,
    #[serde(default)]
    panel: usize,
}

impl Bookmark {
    fn capture(a: &super::Atlas) -> Self {
        let n = &a.catalog.nodes[a.current];
        let file = &a.catalog.nodes[a.catalog.file(a.current)];
        Self {
            path: file.key.clone(),
            symbol: matches!(n.kind, Kind::Symbol(_)).then(|| n.label.clone()),
            folder: file.kind == Kind::Folder,
            kind: a.filter.kind,
            exact: a.filter.exact,
            grouped: a.filter.grouped,
            drill: a.drill,
            camera: a.camera,
            section: a.section,
            panel: a.panel,
        }
    }
    fn apply(&self, a: &mut super::Atlas, id: usize) {
        a.go(id);
        a.filter = Filter {
            kind: self.kind,
            exact: self.exact,
            grouped: self.grouped,
        };
        a.camera = self.camera;
        a.drill = self.drill;
        a.panel = self.panel.min(2);
        a.section = match (self.section, a.catalog.nodes[id].kind) {
            (1 | 2, _)
            | (3, Kind::Folder)
            | (4, Kind::File(_) | Kind::Symbol(_))
            | (5, Kind::Symbol(_))
                if id != 0 =>
            {
                self.section
            }
            _ => 0,
        };
    }

    fn resolve(&self, c: &Catalog) -> Option<usize> {
        let id = *c.ids.get(&self.path)?;
        if self.folder != (c.nodes[id].kind == Kind::Folder) {
            return None;
        }
        let Some(label) = &self.symbol else {
            return Some(id);
        };
        let mut matches = c.nodes[id]
            .children
            .iter()
            .copied()
            .filter(|&s| c.nodes[s].label == *label);
        let unique = matches.next()?;
        matches.next().is_none().then_some(unique)
    }
}

#[derive(Default)]
pub struct Workspace {
    pub(super) history: history::History,
    pub page: Page,
    pub(super) review: super::review::Review,
    projects: BTreeMap<String, Journal>,
    notebook_check: crate::text::reader::trail::Check,
    root: String,
    last: Option<usize>,
    pub inspector: bool,
    pub show_selection: bool,
    pinned_selection: Option<(String, usize)>,
    pub(super) unavailable: bool,
    pub(super) preview: super::inspector::Preview,
}

impl Workspace {
    pub fn restore(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            projects: cc
                .storage
                .and_then(|s| eframe::get_value(s, STORAGE))
                .unwrap_or_default(),
            ..Default::default()
        }
    }

    pub fn preview_reset(&mut self) {
        let tab = self.preview.tab;
        self.preview = Default::default();
        self.preview.tab = tab;
    }
    pub(crate) fn last_read(&self) -> Option<&Mark> {
        self.projects.get(&self.root)?.last_read.as_ref()
    }
    pub(crate) fn save(&mut self, storage: &mut dyn eframe::Storage, last_read: Option<Mark>) {
        if !self.root.is_empty() {
            self.journal().last_read = last_read;
        }
        eframe::set_value(storage, STORAGE, &self.projects);
    }
    pub(super) fn reviewed(&self) -> Option<String> {
        self.projects.get(&self.root)?.reviewed.clone()
    }
    pub(super) fn mark(&mut self, head: String) {
        self.journal().reviewed = Some(head);
    }
    pub fn remember(&mut self, atlas: &super::Atlas) {
        if self.root.is_empty() || atlas.catalog.nodes.len() < 2 {
            return;
        }
        let state = Layout {
            page: self.page,
            inspector: self.inspector,
            map: Bookmark::capture(atlas),
        };
        self.journal().layout = Some(state);
    }
    pub fn resume(&mut self, atlas: &mut super::Atlas) {
        let Some(state) = self
            .projects
            .get(&self.root)
            .and_then(|j| j.layout.as_ref())
        else {
            return;
        };
        self.page = state.page;
        self.inspector = state.inspector;
        if let Some(id) = state.map.resolve(&atlas.catalog) {
            state.map.apply(atlas, id);
            self.history = Default::default();
            self.show_selection = false;
            self.pinned_selection = None;
        } else {
            self.inspector = false;
            self.unavailable = true;
        }
    }

    pub fn switch(&mut self, root: &Path) {
        self.history = Default::default();
        self.show_selection = false;
        self.pinned_selection = None;
        self.unavailable = false;
        self.review = Default::default();
        self.notebook_check = Default::default();
        self.root = root
            .canonicalize()
            .unwrap_or_else(|_| root.to_owned())
            .to_string_lossy()
            .into_owned();
        self.page = Page::Explore;
        self.last = None;
        self.inspector = false;
        self.preview = Default::default();
    }
    pub(crate) fn stops(&mut self) -> &mut Vec<crate::text::reader::trail::Mark> {
        &mut self.journal().stops
    }
    pub fn depth(&self) -> Depth {
        self.projects
            .get(&self.root)
            .map(|j| j.depth)
            .unwrap_or_default()
    }
    pub fn depth_control(&mut self, ui: &mut Ui) {
        let depth = self.depth();
        ui.menu_button(depth.name(), |ui| {
            ui.weak("Reading depth for this project");
            for (d, hint) in [
                (Depth::Understand, "Plain language and a starting point"),
                (Depth::Develop, "Source and relationships"),
                (Depth::Inspect, "Locations and analysis limits"),
            ] {
                if ui
                    .selectable_label(depth == d, d.name())
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.journal().depth = d;
                    ui.close();
                }
            }
        });
    }
    pub(super) fn feature_groups(&mut self) -> &mut BTreeMap<String, String> {
        &mut self.journal().feature_groups
    }
    fn journal(&mut self) -> &mut Journal {
        self.projects.entry(self.root.clone()).or_default()
    }
}

pub(crate) const DESTINATIONS: [(Page, &str, &str); 6] = [
    (Page::Overview, "Overview", "Choose a starting point"),
    (Page::Explore, "Explore", "Maps, calls, flow and diagrams"),
    (Page::Explore, "Code", "Read and edit source"),
    (
        Page::Changes,
        "Review",
        "Compare changes and check evidence",
    ),
    (
        Page::Health,
        "Health",
        "Inspect complexity and uncertain links",
    ),
    (Page::Saved, "Notebook", "Saved maps and reading trails"),
];

pub(crate) fn navigate(app: &mut App, page: Page, source: bool) {
    let code = matches!(app.mode, Mode::Text | Mode::Read);
    app.workspace.page = page;
    if source && !code {
        app.set_mode(Mode::Text);
    } else if page == Page::Explore && !source && code {
        app.set_mode(Mode::Atlas);
    }
    if source && app.open_file.is_none() {
        let c = &app.atlas.catalog;
        if let Some(node) = c
            .nodes
            .get(c.start)
            .filter(|n| matches!(n.kind, Kind::File(_)))
        {
            app.select(crate::app::Selection::File(node.key.clone()));
        }
    }
}

pub fn navigation(ui: &mut Ui, app: &mut App) {
    history::controls(ui, app);
    ui.separator();
    let code = matches!(app.mode, Mode::Text | Mode::Read);
    for (page, label, hint) in DESTINATIONS {
        let source = label == "Code";
        let active = app.workspace.page == page && (page != Page::Explore || code == source);
        if ui
            .selectable_label(active, label)
            .on_hover_text(hint)
            .clicked()
            && !active
        {
            navigate(app, page, source);
        }
    }
    if ui.available_width() > 545. {
        ui.toggle_value(&mut app.workspace.show_selection, "Inspect selection");
    }
    if ui.available_width() > 305. {
        ui.separator();
        app.workspace.depth_control(ui);
    }
    if app.repo.is_some() && ui.available_width() > 420. {
        ui.separator();
        if ui
            .add(
                egui::Button::new(format!("{}  /  Switch", name(app)))
                    .truncate()
                    .frame(false),
            )
            .on_hover_text("Switch repository")
            .clicked()
        {
            app.show_open_popup = true;
        }
    }
}

pub fn record_visit(app: &mut App) {
    let a = &app.atlas;
    if app.workspace.last == Some(a.current) || a.catalog.nodes.is_empty() {
        return;
    }
    app.workspace.last = Some(a.current);
    let file = &a.catalog.nodes[a.catalog.file(a.current)];
    if matches!(file.kind, Kind::File(_)) {
        app.workspace.journal().visited.insert(file.key.clone());
    }
}

pub fn explore_tools(ui: &mut Ui, app: &mut App) {
    if app.mode != Mode::Atlas || app.atlas.catalog.nodes.len() < 2 {
        return;
    }
    let a = &app.atlas;
    let n = &a.catalog.nodes[a.current];
    let file = &a.catalog.nodes[a.catalog.file(a.current)];
    let journal = app.workspace.journal();
    let exists = journal.maps.iter().position(|m| {
        m.path == file.key
            && m.kind == a.filter.kind
            && m.exact == a.filter.exact
            && m.symbol.as_deref() == matches!(n.kind, Kind::Symbol(_)).then_some(n.label.as_str())
    });
    if ui
        .button(if exists.is_some() { "Unpin" } else { "Pin map" })
        .clicked()
    {
        if let Some(i) = exists {
            journal.maps.remove(i);
        } else {
            journal.maps.push(Bookmark::capture(a));
        }
    }
    if !matches!(n.kind, Kind::Folder)
        && ui
            .toggle_value(&mut app.workspace.inspector, "Inspector")
            .clicked()
    {
        app.atlas.expanded = false;
    }
    ui.toggle_value(&mut app.atlas.expanded, "Canvas only")
        .on_hover_text("Hide panels · Esc to restore");
}

pub(super) fn jump(app: &mut App, id: usize) {
    app.selection = None;
    app.workspace.page = Page::Explore;
    app.set_mode(Mode::Atlas);
    app.atlas.go(id);
    app.atlas.panel = 0;
    app.atlas.expanded = false;
}

pub(super) fn start_tour(app: &mut App) {
    let c = app.atlas.catalog.clone();
    jump(
        app,
        c.tour
            .first()
            .and_then(|it| c.ids.get(&it.path))
            .copied()
            .unwrap_or(c.start),
    );
    app.atlas.panel = 1;
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(t::space_3());
    ui.label(RichText::new(title).strong().size(t::FONT_HEADING));
    ui.add_space(3.);
}

fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t::surface_e0())
        .stroke((1., t::border_strong()))
        .corner_radius(t::CORNER_MD)
        .inner_margin(t::space_4())
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui);
        });
}

fn overview(ui: &mut Ui, app: &mut App, idx: &Index) {
    let c = app.atlas.catalog.clone();
    let Some(m) = app.cached_metrics.clone() else {
        return;
    };
    ui.label(RichText::new(name(app)).size(30.).strong());
    ui.horizontal_wrapped(|ui| {
        for (label, count) in [
            ("Files", idx.files.len()),
            ("Symbols", idx.symbols.len()),
            ("Lines", m.total_loc),
            ("Entry points", m.entrypoints.len()),
        ] {
            ui.strong(count.to_string());
            ui.colored_label(t::text_secondary(), label);
            ui.add_space(t::space_3());
        }
    });
    if idx.files.is_empty() || c.nodes.len() < 2 {
        ui.label("No supported source found. Open a folder with Rust, Python, Go, JavaScript or TypeScript files.");
        if ui.button("Choose folder").clicked() {
            app.browse_folder();
        }
        return;
    }
    if c.guide.source_files == 0 {
        ui.colored_label(t::warning(),"No supported source language detected. Files are available for browsing, but links and complexity may be unavailable.");
    }
    let mut source = None;
    ui.add_space(8.);
    match app.workspace.depth() {
        Depth::Understand => {
            ui.label("Pick a question to begin. Open a file to check what the code actually says.");
            ui.horizontal_wrapped(|ui| {
                if ui.button("How does it work?").clicked() {
                    start_tour(app);
                }
                if ui.button("Where is a feature?").clicked() {
                    app.atlas.finder.features();
                }
                if ui.button("What did AI change?").clicked() {
                    app.workspace.page = Page::Changes;
                }
                if ui.button("Read the starting file").clicked() {
                    app.set_mode(Mode::Text);
                    app.select(crate::app::Selection::File(c.nodes[c.start].key.clone()));
                }
            });
        }
        Depth::Inspect => {
            ui.monospace(format!(
                "{} indexed edges · {} source files · {}",
                idx.edges.len(),
                c.guide.source_files,
                c.head.as_deref().unwrap_or("No Git revision")
            ));
            ui.weak(
                "Index includes local files. A name match alone cannot confirm a runtime call.",
            );
        }
        Depth::Develop => {}
    }
    card(ui, |ui| {
        ui.label(
            RichText::new("START HERE")
                .small()
                .color(t::info())
                .strong(),
        );
        let start = &c.nodes[c.start];
        ui.label(RichText::new(&start.key).size(21.).strong());
        let purpose = start
            .children
            .iter()
            .filter_map(|&id| match c.nodes[id].kind {
                Kind::Symbol(i) => {
                    let doc = idx.symbols[i].doc.trim();
                    (!doc.is_empty()).then_some(doc)
                }
                _ => None,
            })
            .next();
        if let Some((path, line, text)) = &c.guide.description {
            ui.label(text);
            if ui
                .link(format!("Project description · {path}:{line}"))
                .clicked()
            {
                source = Some((path.as_str(), Some(*line)));
            }
        } else if let Some(sentence) = purpose {
            let note = sentence
                .split_whitespace()
                .take(50)
                .collect::<Vec<_>>()
                .join(" ");
            let end = note.find(". ").map_or(note.len(), |i| i + 1);
            let snippet: String = note[..end].chars().take(180).collect();
            let suffix = if snippet.ends_with(['.', '?', '!']) {
                ""
            } else {
                "…"
            };
            ui.label(format!("{snippet}{suffix}"));
        }
        ui.weak(if m.entrypoints.is_empty() {
            "No declared entry point found. This file was selected by connectivity."
        } else {
            "Suggested starting file based on entry points and indexed links."
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Button::new("Explore dependencies")
                        .fill(t::surface_selected())
                        .stroke((1., t::accent())),
                )
                .clicked()
            {
                jump(app, c.start);
            }
            if ui.button("Guided tour").clicked() {
                start_tour(app);
            }
            if ui.button("Browse all files").clicked() {
                jump(app, 0);
            }
            if ui
                .button("Feature Explorer")
                .on_hover_text("Scan local source for routes and requests")
                .clicked()
            {
                app.atlas.finder.features();
            }
            if ui.button("Find evidence").clicked() {
                app.atlas.finder.start("");
            }
            if let Some(root) = &app.repo {
                app.workspace
                    .review
                    .services
                    .show(ui, root, &app.recent_repos);
            }
            if ui.button("Repo 101").clicked() {
                jump(app, c.start);
                app.atlas.panel = 2;
            }
        });
    });
    let mut go = None;
    let mut manifest = None;
    let mut components = |ui: &mut Ui| {
        section(ui, "Components by size");
        if let Some(id) = canvas::overview(ui, &c) {
            go = Some(id);
        }
        if !c.guide.packages.is_empty() {
            section(ui, "Package candidates");
            ui.weak("Inferred from manifests. Open a folder or inspect its manifest.");
            ScrollArea::vertical()
                .id_salt("manifests")
                .max_height(146.)
                .show_rows(ui, t::row_height(), c.guide.packages.len(), |ui, range| {
                    for &(id, file) in &c.guide.packages[range] {
                        ui.horizontal(|ui| {
                            if ui.small_button(&c.nodes[file].label).clicked() {
                                manifest = Some((c.nodes[file].key.as_str(), None));
                            }
                            let path = if id == 0 {
                                "Repository root"
                            } else {
                                c.nodes[id].key.as_str()
                            };
                            if ui.link(path).clicked() {
                                go = Some(id);
                            }
                        });
                    }
                });
        }
        section(ui, "Entry points");
        for file in m.entrypoints.iter().take(6) {
            if ui.link(file).clicked() {
                go = c.ids.get(file).copied();
            }
        }
        if m.entrypoints.is_empty() {
            ui.weak("No entry point detected.");
        }
    };
    let mut target = None;
    let mut links = |ui: &mut Ui| {
        section(ui, "Across component boundaries");
        ui.weak("Grouped by package or folder. Name matches may cross unrelated code.");
        if c.boundaries.is_empty() {
            ui.weak("No cross-component links resolved.");
        }
        for link in c.boundaries.iter().take(6) {
            let (a, b, count, i) = (link.from, link.to, link.links, link.edge);
            ui.horizontal_wrapped(|ui| {
                if ui.link(&c.nodes[a].key).clicked() {
                    target = Some(a);
                }
                ui.label(crate::icons::glyph(crate::icons::ARROW_RIGHT, 15.).color(t::success()));
                if ui.link(&c.nodes[b].key).clicked() {
                    target = Some(b);
                }
                if ui
                    .small_button(format!(
                        "{} exact · {} by name",
                        link.exact,
                        count - link.exact
                    ))
                    .on_hover_text(format!(
                        "{} exact, {} by name. Open representative source.",
                        link.exact,
                        count - link.exact
                    ))
                    .clicked()
                {
                    source = c.location(idx, i);
                }
            });
        }
        section(ui, "Frequently used files");
        for &(id, (count, exact)) in &c.hubs {
            if ui
                .link(format!(
                    "{}    ·    {exact} exact · {} by name",
                    c.nodes[id].key,
                    count - exact
                ))
                .clicked()
            {
                target = Some(id);
            }
        }
    };
    if ui.available_width() > 860. {
        ui.columns(2, |cols| {
            card(&mut cols[0], &mut components);
            card(&mut cols[1], &mut links);
        });
    } else {
        card(ui, &mut components);
        card(ui, &mut links);
    }
    section(ui, "Suggested first read");
    for (i, item) in c.tour.iter().take(4).enumerate() {
        ui.horizontal_wrapped(|ui| {
            if ui.link(format!("{}    {}", i + 1, item.path)).clicked() {
                go = c.ids.get(&item.path).copied();
            }
            ui.weak(item.why.chars().take(110).collect::<String>());
        });
    }
    if !c.guide.decisions.is_empty() {
        section(ui, "Where decisions happen");
        ui.weak("Functions with the most independent paths outside likely tests and examples. Complexity is a clue to business logic.");
        for &(id, score) in &c.guide.decisions {
            let node = &c.nodes[id];
            if ui
                .link(format!(
                    "{}    ·    {}    ·    complexity {score}",
                    node.label, node.key
                ))
                .clicked()
            {
                go = Some(id);
            }
        }
    }
    if let Some((path, line)) = source.or(manifest) {
        app.select(super::Selection::File(path.into()));
        app.set_mode(Mode::Text);
        app.jump_line = line;
    }
    if let Some(id) = go.or(target) {
        jump(app, id);
    }
    section(ui, "Check before changing");
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "{} dependency cycles    ·    {:.1}% ambiguous or unresolved links",
            m.cycles.len(),
            m.unresolved_pct * 100.
        ));
        if ui.button("Inspect health").clicked() {
            app.workspace.page = Page::Health;
        }
    });
}

fn saved(ui: &mut Ui, app: &mut App, idx: &Index) {
    ui.heading("Reading trail");
    let workspace = &mut app.workspace;
    let key = workspace.root.clone();
    let journal = workspace.projects.entry(key).or_default();
    if let Some(stop) = crate::text::reader::trail::list(
        ui,
        &mut journal.stops,
        idx,
        app.repo.as_deref(),
        &mut workspace.notebook_check,
        &app.dirty_edits,
    ) {
        stop.open(app);
        return;
    }
    ui.separator();
    let c = app.atlas.catalog.clone();
    let j = app.workspace.journal();
    ui.heading("Saved maps");
    ui.weak("Maps and reading progress stay on this device, grouped by repository.");
    let visited = j
        .visited
        .iter()
        .filter(|path| c.ids.contains_key(*path))
        .count();
    ui.horizontal(|ui| {
        ui.label(format!("{visited} of {} files explored", idx.files.len()));
        if ui.button("Reset progress").clicked() {
            j.visited.clear();
        }
    });
    ui.add(egui::ProgressBar::new(
        visited as f32 / idx.files.len().max(1) as f32,
    ));
    ui.add_space(14.);
    if j.maps.is_empty() {
        ui.label(
            "Choose Pin map in Atlas to keep a file, folder or symbol with its current filters.",
        );
    }
    let mut open = None;
    let mut remove = None;
    for (i, m) in j.maps.iter().enumerate() {
        let id = m.resolve(&c);
        ui.horizontal_wrapped(|ui| {
            let label = if m.path.is_empty() {
                "Repository"
            } else {
                &m.path
            };
            let button = ui.add_enabled(id.is_some(), egui::Button::new(label));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            if button.clicked() {
                open = id.map(|id| (id, m.clone()));
            }
            if let Some(s) = &m.symbol {
                ui.strong(s);
            }
            ui.weak(match m.kind {
                Some(EdgeKind::Call) => "Calls",
                Some(EdgeKind::Import) => "Imports",
                None => "All links",
            });
            if m.exact {
                ui.weak("Exact only");
            }
            if id.is_none() {
                ui.colored_label(t::warning(), "Missing or ambiguous");
            }
            if ui.small_button("Remove").clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        j.maps.remove(i);
    }
    if let Some((id, map)) = open {
        jump(app, id);
        map.apply(&mut app.atlas, id);
    }
}

pub fn body(ui: &mut Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        return;
    };
    let page = app.workspace.page;
    egui::Frame::new()
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            if page == Page::Health {
                crate::health::ui(ui, app);
                return;
            }
            ScrollArea::vertical()
                .id_salt(("workspace", page as u8))
                .auto_shrink([false, false])
                .show(ui, |ui| match page {
                    Page::Overview => overview(ui, app, &idx),
                    Page::Saved => saved(ui, app, &idx),
                    Page::Changes => super::review::ui(ui, app),
                    _ => {}
                });
        });
}

#[cfg(test)]
mod tests {
    use super::super::Atlas;
    use super::*;
    use repowalk_core::model::{FileEntry, Symbol, SymbolKind};

    fn snapshot(lines: &[usize]) -> Atlas {
        let mut idx = Index::new(".");
        idx.files.push(FileEntry {
            path: "a.py".into(),
            lang: "python".into(),
            mtime: 0,
            lines: 90,
            is_entrypoint: true,
        });
        for line in lines {
            idx.symbols.push(Symbol {
                id: format!("a.py:{line}"),
                name: "process".into(),
                kind: SymbolKind::Function,
                signature: String::new(),
                doc: String::new(),
                start_line: *line,
                end_line: line + 2,
                file: "a.py".into(),
                container: None,
            });
        }
        Atlas::new(Catalog::build(&idx))
    }
    #[test]
    fn layout_survives_moves_but_never_guesses_an_ambiguous_symbol() {
        let mut w = Workspace::default();
        w.switch(Path::new("."));
        let mut a = snapshot(&[2]);
        a.go(a.catalog.ids["a.py:2"]);
        a.camera.scale = 1.45;
        a.section = 5;
        a.panel = 1;
        a.filter.exact = true;
        w.inspector = true;
        w.page = Page::Saved;
        w.remember(&a);
        w.switch(Path::new("."));
        let mut moved = snapshot(&[5]);
        w.resume(&mut moved);
        assert_eq!(moved.current, moved.catalog.ids["a.py:5"]);
        assert_eq!(moved.section, 5);
        assert_eq!(moved.panel, 1);
        assert!(moved.filter.exact && w.inspector && w.history.is_empty());
        assert_eq!(w.page, Page::Saved);
        assert_eq!(moved.camera.scale, 1.45);
        for lines in [vec![5, 30], vec![]] {
            let mut stale = snapshot(&lines);
            w.resume(&mut stale);
            assert!(w.unavailable && !w.inspector);
            assert_eq!(stale.current, stale.catalog.start);
        }
        w.switch(Path::new("different-repository"));
        let mut other = snapshot(&[2]);
        w.resume(&mut other);
        assert!(!w.unavailable && !other.filter.exact);
    }
}
