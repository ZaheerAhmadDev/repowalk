//! Project-level destinations, separate from the active document and its lenses.
use super::{canvas, name, t, App, Catalog, Filter, Kind, Mode};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::model::{EdgeKind, Index};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const STORAGE: &str = "workspace-v1";
#[derive(Default, Clone, Copy, PartialEq, Debug, Eq)]
pub enum Page {
    Overview,
    #[default]
    Explore,
    Changes,
    Health,
    Saved,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct Journal {
    #[serde(default)]
    reviewed: Option<String>,
    maps: Vec<Bookmark>,
    visited: BTreeSet<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Bookmark {
    path: String,
    symbol: Option<String>,
    folder: bool,
    kind: Option<EdgeKind>,
    exact: bool,
}

impl Bookmark {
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
    pub page: Page,
    pub(super) review: super::review::Review,
    projects: BTreeMap<String, Journal>,
    root: String,
    last: Option<usize>,
    pub inspector: bool,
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
        self.preview = Default::default();
    }
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, STORAGE, &self.projects);
    }
    pub(super) fn reviewed(&self) -> Option<String> {
        self.projects.get(&self.root)?.reviewed.clone()
    }
    pub(super) fn mark(&mut self, head: String) {
        self.journal().reviewed = Some(head);
    }
    pub fn switch(&mut self, root: &Path) {
        self.review = Default::default();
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
    fn journal(&mut self) -> &mut Journal {
        self.projects.entry(self.root.clone()).or_default()
    }
}

pub fn navigation(ui: &mut Ui, app: &mut App) {
    for (page, label) in [
        (Page::Overview, "Overview"),
        (Page::Explore, "Explore"),
        (Page::Changes, "Changes"),
        (Page::Health, "Health"),
        (Page::Saved, "Saved"),
    ] {
        if ui
            .selectable_label(app.workspace.page == page, label)
            .clicked()
        {
            app.workspace.page = page;
        }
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
            journal.maps.push(Bookmark {
                path: file.key.clone(),
                symbol: matches!(n.kind, Kind::Symbol(_)).then(|| n.label.clone()),
                folder: file.kind == Kind::Folder,
                kind: a.filter.kind,
                exact: a.filter.exact,
            });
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
    app.set_mode(Mode::Atlas);
    app.atlas.go(id);
    app.atlas.panel = 0;
    app.atlas.expanded = false;
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(10.);
    ui.label(RichText::new(title).strong().size(17.));
    ui.add_space(3.);
}

fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t::surface_e2())
        .stroke((1., t::border_subtle()))
        .corner_radius(10)
        .inner_margin(16.)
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
    ui.weak(format!(
        "{} files    /    {} symbols    /    {} lines    /    {} entry points",
        idx.files.len(),
        idx.symbols.len(),
        m.total_loc,
        m.entrypoints.len()
    ));
    if idx.files.is_empty() || c.nodes.len() < 2 {
        ui.label("No supported source found. Open a folder with Rust, Python, Go, JavaScript or TypeScript files.");
        if ui.button("Choose folder").clicked() {
            app.browse_folder();
        }
        return;
    }
    ui.add_space(8.);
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
                Kind::Symbol(i) => idx.symbols[i]
                    .doc
                    .lines()
                    .next()
                    .filter(|s| !s.trim().is_empty()),
                _ => None,
            })
            .next();
        if let Some(sentence) = purpose {
            ui.label(format!(
                "Source note     {}",
                sentence.chars().take(180).collect::<String>()
            ));
        } else {
            ui.weak("Project purpose unknown. Start with the indexed relationships below.");
        }
        ui.weak(if m.entrypoints.is_empty() {
            "No declared entry point found. This file was selected by connectivity."
        } else {
            "Suggested starting file based on entry points and indexed links."
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Explore dependencies").clicked() {
                jump(app, c.start);
            }
            if ui.button("Guided tour").clicked() {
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
            if ui.button("Browse all files").clicked() {
                jump(app, 0);
            }
            if ui.button("Find evidence").clicked() {
                app.atlas.finder.start("");
            }
            if ui.button("Repo 101").clicked() {
                jump(app, c.start);
                app.atlas.panel = 2;
            }
        });
    });
    let mut go = None;
    let mut components = |ui: &mut Ui| {
        section(ui, "Components by size");
        if let Some(id) = canvas::overview(ui, &c) {
            go = Some(id);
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
        ui.weak("Folder and file groups · exact and name-only links");
        if c.boundaries.is_empty() {
            ui.weak("No cross-component links resolved.");
        }
        for &(a, b, count, i) in c.boundaries.iter().take(6) {
            ui.horizontal_wrapped(|ui| {
                if ui.link(&c.nodes[a].label).clicked() {
                    target = Some(a);
                }
                ui.label(crate::icons::glyph(crate::icons::ARROW_RIGHT, 15.).color(t::success()));
                if ui.link(&c.nodes[b].label).clicked() {
                    target = Some(b);
                }
                if ui
                    .small_button(format!("{count} links"))
                    .on_hover_text("Inspect a contributing file")
                    .clicked()
                {
                    target = c.location(idx, i).and_then(|(p, _)| c.ids.get(p).copied());
                }
            });
        }
        section(ui, "Frequently used files");
        for &(id, count) in &c.hubs {
            if ui
                .link(format!(
                    "{}    ·    {count} incoming links",
                    c.nodes[id].key
                ))
                .clicked()
            {
                target = Some(id);
            }
        }
    };
    if ui.available_width() > 860. {
        ui.columns(2, |cols| {
            components(&mut cols[0]);
            links(&mut cols[1]);
        });
    } else {
        components(ui);
        links(ui);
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
            if ui
                .add_enabled(id.is_some(), egui::Button::new(label))
                .clicked()
            {
                open = id.map(|id| {
                    (
                        id,
                        Filter {
                            kind: m.kind,
                            exact: m.exact,
                        },
                    )
                });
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
    if let Some((id, f)) = open {
        jump(app, id);
        app.atlas.filter = f;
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
