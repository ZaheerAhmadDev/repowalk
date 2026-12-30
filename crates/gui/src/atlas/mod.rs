//! One bounded neighborhood at a time, with a virtualized escape hatch for
//! every list. The atlas never opens editor buffers while browsing.
mod assistant;
mod canvas;
pub mod evidence;
pub mod inspector;
mod review;
mod runtime;
mod spatial;
pub mod workspace;
pub use canvas::motif;
mod data;
mod details;
mod guide;
mod journey;
mod lineage;
mod questions;
use crate::{
    app::{App, Mode, Selection},
    sidebar::{self, Meta},
    theme as t,
};
pub use data::Catalog;
use data::{Filter, Kind, View};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::model::{Confidence, EdgeKind, Index};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Location {
    id: usize,
    camera: canvas::Camera,
    drill: bool,
    section: usize,
    panel: usize,
    filter: Filter,
}
#[derive(Default)]
pub struct Atlas {
    pub catalog: Arc<Catalog>,
    spatial: spatial::Map,
    current: usize,
    camera: canvas::Camera,
    drill: bool,
    pub expanded: bool,
    filter: Filter,
    cached: Option<(usize, Filter, Arc<View>)>,
    impact: Option<data::Impact>,
    section: usize,
    panel: usize,
    pub(crate) runtime: runtime::Runtime,
    pub finder: evidence::Finder,
    pub assistant: assistant::Assistant,
}

impl Atlas {
    pub(crate) fn runtime_controls(&mut self, ui: &mut Ui, idx: &Arc<Index>) {
        if self.runtime.controls(ui, idx, &self.catalog) {
            self.cached = None;
        }
    }
    pub fn new(catalog: Catalog) -> Self {
        Self {
            current: catalog.start,
            catalog: Arc::new(catalog),
            ..Default::default()
        }
    }

    fn location(&self) -> Location {
        Location {
            id: self.current,
            camera: self.camera,
            drill: self.drill,
            section: self.section,
            panel: self.panel,
            filter: self.filter,
        }
    }
    fn restore_location(&mut self, loc: Location) {
        self.current = loc.id;
        self.camera = loc.camera;
        self.drill = loc.drill;
        self.section = loc.section;
        self.panel = loc.panel;
        self.filter = loc.filter;
        self.impact = None;
    }
    fn go(&mut self, id: usize) {
        if id != self.current {
            if let Some((old, filter, view)) = &self.cached {
                if *old == self.current && *filter == self.filter {
                    self.spatial.follow(*old, id, view);
                }
            }
            self.camera = Default::default();
            self.drill = false;
            self.current = id;
            self.section = 0;
        }
    }

    pub fn tour(&self, idx: &Index) -> std::borrow::Cow<'_, [repowalk_core::tour::TourItem]> {
        if self.catalog.nodes.is_empty() {
            repowalk_core::tour::tour(idx, idx.files.len()).into()
        } else {
            self.catalog.tour.as_slice().into()
        }
    }

    pub fn follow(&mut self, selection: Option<&Selection>) {
        if let Some(Selection::File(key) | Selection::Symbol(key)) = selection {
            if let Some(&id) = self.catalog.ids.get(key) {
                self.go(id);
            }
        }
    }

    /// Handle j/k inside the visible Atlas tour without materializing a list.
    pub fn step_tour(&mut self, forward: bool) -> bool {
        if self.panel != 1 || self.catalog.tour.is_empty() {
            return false;
        }
        let c = &self.catalog;
        let key = &c.nodes[c.file(self.current)].key;
        let next = match c.tour_position(key) {
            None => 0,
            Some(i) if forward => (i + 1).min(c.tour.len() - 1),
            Some(i) => i.saturating_sub(1),
        };
        self.go(c.ids[&c.tour[next].path]);
        true
    }

    fn view(&mut self, idx: &Index) -> Arc<View> {
        if let Some((id, f, v)) = &self.cached {
            if (*id, *f) == (self.current, self.filter) {
                return v.clone();
            }
        }
        let v = Arc::new(self.catalog.with_trace(
            idx,
            self.current,
            self.filter,
            self.runtime.overlay.as_ref(),
        ));
        self.impact = None;
        self.cached = Some((self.current, self.filter, v.clone()));
        v
    }
}

pub fn brand(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(t::space_6()), egui::Sense::hover());
    let p = ui.painter();
    let a = rect.center() + egui::vec2(-7., 0.);
    for y in [-7., 7.] {
        let b = rect.center() + egui::vec2(7., y);
        p.line_segment([a, b], (2., t::info()));
        p.circle_filled(b, 3.5, t::info());
    }
    p.circle_filled(a, 4., t::info());
    ui.label(RichText::new("RepoWalk").strong().size(t::FONT_HEADING));
}

fn name(app: &App) -> String {
    app.repo
        .as_deref()
        .and_then(|p| p.file_name())
        .map_or_else(|| "Repository".into(), |s| s.to_string_lossy().into_owned())
}

pub fn sidebar(ui: &mut Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else { return };
    let title = name(app);
    let a = &mut app.atlas;
    let c = a.catalog.clone();
    if c.nodes.is_empty() {
        return;
    }
    ui.add(egui::Label::new(RichText::new(title).size(t::FONT_HEADING).strong()).truncate());
    ui.weak(format!(
        "{} files   ·   {} symbols",
        idx.files.len(),
        idx.symbols.len()
    ));
    if let Some(m) = &app.cached_metrics {
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), t::space_1()),
            egui::Sense::hover(),
        );
        let mut x = r.left();
        for (lang, count) in &m.langs {
            let w = r.width() * *count as f32 / idx.files.len().max(1) as f32;
            ui.painter().rect_filled(
                egui::Rect::from_min_size(egui::pos2(x, r.top()), egui::vec2(w, r.height())),
                2,
                t::module_color(lang),
            );
            x += w;
        }
        ui.horizontal_wrapped(|ui| {
            for (lang, count) in m.langs.iter().take(3) {
                ui.label(
                    RichText::new(format!("{lang}  {count}"))
                        .small()
                        .color(t::module_color(lang)),
                );
            }
            if m.langs.len() > 3 {
                ui.menu_button(format!("+{} more", m.langs.len() - 3), |ui| {
                    for (lang, n) in m.langs.iter().skip(3) {
                        ui.label(format!("{lang}  {n}"));
                    }
                });
            }
        });
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().button_padding.x = t::space_2();
        ui.selectable_value(&mut a.panel, 0, "Browse");
        ui.selectable_value(&mut a.panel, 1, "Tour");
        ui.selectable_value(&mut a.panel, 2, "Repo 101");
    });
    if a.panel == 2 {
        crate::onboard::ui(ui, app);
        return;
    }
    if a.panel == 1 {
        let current = &c.nodes[c.file(a.current)].key;
        if let Some(path) = sidebar::tour::steps(ui, &c, Some(current), ui.available_height()) {
            a.go(c.ids[path]);
        }
        return;
    }
    let file = c.file(a.current);
    let dir = if c.nodes[file].kind == Kind::Folder {
        file
    } else {
        c.nodes[file].parent
    };
    let node = &c.nodes[dir];
    ui.horizontal(|ui| {
        if ui
            .add_enabled(dir != 0, egui::Button::new("Up"))
            .on_hover_text("Parent folder")
            .clicked()
        {
            a.go(node.parent);
        }
        if ui
            .add(egui::Button::new(&node.label).frame(false).truncate())
            .on_hover_text("Focus folder")
            .clicked()
        {
            a.go(dir);
        }
    });
    let children = &node.children;
    let symbols = &c.nodes[file].children;
    let show_symbols = file != dir && !symbols.is_empty();
    let height = ui.available_height();
    ScrollArea::vertical()
        .id_salt(("atlas-files", dir))
        .max_height(if show_symbols { height * 0.5 } else { height })
        .show_rows(ui, t::row_height(), children.len(), |ui, range| {
            for i in range {
                let id = children[i];
                let n = &c.nodes[id];
                let response = match n.kind {
                    Kind::Folder => sidebar::data_row(
                        ui,
                        id == file,
                        id,
                        format!("{}/", n.label),
                        Some(Meta::muted(&n.children.len().to_string())),
                    ),
                    Kind::File(f) => sidebar::file_data_row(
                        ui,
                        id == file,
                        id,
                        &n.key,
                        &n.label,
                        idx.files[f]
                            .is_entrypoint
                            .then(|| Meta::tinted("entry", t::success())),
                    ),
                    _ => continue,
                };
                if response.clicked() {
                    a.go(id);
                }
            }
        });
    if show_symbols {
        ui.separator();
        t::section_header(ui, &format!("Symbols   {}", symbols.len()));
        ScrollArea::vertical()
            .id_salt(("atlas-symbols", file))
            .show_rows(ui, t::row_height(), symbols.len(), |ui, range| {
                for i in range {
                    let id = symbols[i];
                    let n = &c.nodes[id];
                    if let Kind::Symbol(s) = n.kind {
                        let sym = &idx.symbols[s];
                        if sidebar::data_row(
                            ui,
                            id == a.current,
                            id,
                            &n.label,
                            Some(Meta::muted(&format!("L{}", sym.start_line))),
                        )
                        .on_hover_text(&sym.signature)
                        .clicked()
                        {
                            a.go(id);
                        }
                    }
                }
            });
    }
}

pub fn ui(ui: &mut Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else { return };
    let title = name(app);
    if app.workspace.unavailable {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                t::warning(),
                "Your last map target is missing or ambiguous. Showing the starting file.",
            );
            if ui.small_button("Dismiss").clicked() {
                app.workspace.unavailable = false;
            }
        });
    }
    workspace::record_visit(app);
    let a = &mut app.atlas;
    let c = a.catalog.clone();
    if c.nodes.len() <= 1 {
        ui.heading("No indexed files");
        ui.label("Choose a folder with Rust, Python, JavaScript, TypeScript or Go source.");
        if ui.button("Choose folder").clicked() {
            app.browse_folder();
        }
        return;
    }
    let id = a.current;
    let narrow = ui.available_width() < 640.;
    let n = &c.nodes[id];
    let mut path = vec![id];
    while *path.last().unwrap() != 0 {
        path.push(c.nodes[*path.last().unwrap()].parent);
    }
    let mut action = None;
    let mut source = None;
    let sel = match n.kind {
        Kind::File(_) => Some(Selection::File(n.key.clone())),
        Kind::Symbol(_) => Some(Selection::Symbol(n.key.clone())),
        _ => None,
    };
    app.selection = sel.clone();
    ui.spacing_mut().button_padding.x = if narrow { t::space_1() } else { t::space_2() };
    egui::ScrollArea::horizontal()
        .id_salt("atlas-path")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for &part in path.iter().rev() {
                    if part != 0 {
                        ui.weak("/");
                    }
                    let label = if part == 0 {
                        &title
                    } else {
                        &c.nodes[part].label
                    };
                    if ui
                        .add(egui::Button::new(label).frame(false).truncate())
                        .clicked()
                    {
                        a.go(part);
                    }
                }
            })
        });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(if id == 0 {
                "Repository map"
            } else {
                "Dependency map"
            })
            .size(if narrow {
                t::FONT_HEADING
            } else {
                t::ATLAS_TITLE
            })
            .strong(),
        );
        ui.add_space(t::space_2());
        ui.toggle_value(&mut a.drill,"Drill down").on_hover_text("Show contents, members, variables and control flow. Zoom in to reveal these automatically.");
        if sel.is_some() {
            if ui.button("Open source").clicked() {
                action = Some(Mode::Text);
            }
            let mut links = |ui: &mut Ui| {
                if ui.button("Read file").clicked() {
                    action = Some(Mode::Read);
                }
                if ui.button("Focus in graph").clicked() {
                    action = Some(Mode::Graph);
                }
            };
            if narrow { ui.menu_button("More", &mut links); } else {links(ui);}
        }
        if ui
            .add(
                egui::Button::new(RichText::new("Ask AI").color(t::map_colors()[0]))
                    .fill(t::with_alpha(t::map_colors()[0], 28)),
            )
            .clicked()
        {
            let view = a.view(&idx);
            a.assistant.prepare(&c, &idx, a.current, &view);
        }
    });
    let inspector = app.workspace.inspector && id != 0;
    let previous_scale = a.camera.scale;
    if id != 0 {
        egui::Frame::new().fill(t::surface_e0()).corner_radius(t::CORNER_MD).stroke((1.,t::border_strong())).inner_margin(t::space_1()).show(ui,|ui|{
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x=t::space_1();
            if narrow {ui.spacing_mut().button_padding.x=t::space_1();}
            ui.selectable_value(&mut a.filter.kind, None, "All links");
            ui.selectable_value(&mut a.filter.kind, Some(EdgeKind::Call), "Calls");
            ui.selectable_value(&mut a.filter.kind, Some(EdgeKind::Import), "Imports");
            ui.separator();
            ui.checkbox(&mut a.filter.exact, "Exact only");
            ui.checkbox(&mut a.filter.grouped, if narrow {"Group"}else{"Group by component"})
                .on_hover_text("Bundle external links by package manifest or top folder. This is a directory heuristic. Evidence retains individual sites.");
            ui.separator();
            if inspector {a.spatial.controls(ui);} else {a.camera.controls(ui);}
            if a.runtime.controls(ui, &idx, &c) {
                a.spatial=Default::default();
                a.cached = None;
            }
        });});
    }
    if a.current != id {
        ui.ctx().request_repaint();
        return;
    }
    let v = a.view(&idx);
    let inside = n.kind == Kind::Folder;
    if a.drill {
        use details::Choice;
        match c
            .guide
            .details
            .show(ui, &c, &idx, app.analysis.as_deref(), id)
        {
            Some(Choice::Node(next)) => {
                a.go(next);
                ui.ctx().request_repaint();
                return;
            }
            Some(Choice::Control) => {
                app.diagrams.tab = crate::diagrams::DiagramsTab::Control;
                action = Some(Mode::Diagrams);
            }
            Some(Choice::Trace(var)) => {
                if let Some(analysis) = &app.analysis {
                    a.finder.trace_binding(analysis, var);
                }
            }
            Some(Choice::Source) => action = Some(Mode::Text),
            None => {}
        }
    }
    if id == 0 {
        ui.weak("Select a folder or file to see what it uses and what depends on it.");
        if let Some(next) = canvas::overview(ui, &c) {
            a.go(next);
        }
        if ui.button("Go to starting file").clicked() {
            a.go(c.start);
        }
    } else {
        if ui.available_height() > 300. {
            let description = match n.kind {
                Kind::File(i) => format!(
                    "{}   ·   {}   ·   {} lines   ·   {} symbols",
                    if idx.files[i].is_entrypoint {
                        "Entry point"
                    } else {
                        "Source file"
                    },
                    idx.files[i].lang,
                    n.lines,
                    n.children.len()
                ),
                Kind::Symbol(i) if idx.symbols[i].signature.is_empty() => {
                    format!("{:?}   ·   {}", idx.symbols[i].kind, idx.symbols[i].name)
                }
                Kind::Symbol(i) => format!(
                    "{:?}   ·   {}",
                    idx.symbols[i].kind, idx.symbols[i].signature
                ),
                Kind::Folder => format!(
                    "{} items   ·   {} lines   ·   Links across this folder’s boundary",
                    n.children.len(),
                    n.lines
                ),
            };
            ui.add(
                egui::Label::new(RichText::new(description).color(t::text_secondary())).truncate(),
            );
        }
        let pick = if inspector {
            a.spatial.draw(ui, &c, id, &v, a.filter, a.expanded)
        } else {
            canvas::draw(ui, &c, id, &v, &mut a.camera, a.expanded)
        };
        match pick {
            Some(canvas::Pick::Inside) => a.drill = !a.drill,
            Some(canvas::Pick::Inspect) => {
                a.expanded = false;
                app.workspace.inspector = true;
            }
            Some(canvas::Pick::Node(next)) => a.go(next),
            Some(canvas::Pick::Edge(i)) => source = c.location(&idx, i),
            None => (),
        }
    }
    if !inspector && (previous_scale < 1.6) != (a.camera.scale < 1.6) {
        a.drill = a.camera.scale >= 1.6;
        ui.ctx().request_repaint();
    }
    if !a.expanded || id == 0 {
        ui.horizontal_wrapped(|ui| {
            if inside {
                ui.selectable_value(
                    &mut a.section,
                    0,
                    format!("Contents   {}", n.children.len()),
                );
            }
            if id == 0 {
                return;
            }
            ui.selectable_value(
                &mut a.section,
                if inside { 3 } else { 0 },
                format!("Evidence   {}", v.evidence.len()),
            );
            ui.selectable_value(&mut a.section, 1, format!("Used by   {}", v.incoming.len()));
            ui.selectable_value(&mut a.section, 2, format!("Uses   {}", v.outgoing.len()));
            if !inside {
                ui.selectable_value(&mut a.section, 4, "File impact")
                    .on_hover_text("All files that directly or indirectly depend on this file");
            }
            if matches!(n.kind, Kind::Symbol(_)) {
                ui.selectable_value(&mut a.section, 5, "Symbol impact");
            }
            if v.incomplete > 0 {
                ui.weak(format!("{} incomplete", v.incomplete))
                    .on_hover_text("Unknown endpoints appear only in evidence.");
            }
        });
        ui.separator();
        let rows = match a.section {
            4 | 5 => {
                let root = if a.section == 4 { c.file(id) } else { id };
                if a.impact.as_ref().is_none_or(|v| v.root != root) {
                    a.impact = Some(c.impact(&idx, root, a.filter));
                }
                let list = a.impact.as_ref().unwrap();
                ui.weak(format!("Change or remove {} · potential dependents {} · Possible test files by name {} · No tests run", c.nodes[root].label,list.rows.len(),list.tests));
                list.rows.len()
            }
            1 => v.incoming.len(),
            2 => v.outgoing.len(),
            0 if inside => n.children.len(),
            _ => v.evidence.len(),
        };
        if rows == 0 {
            ui.weak("No matching links. Try another symbol or broaden the filters.");
        }
        let mut follow = None;
        ScrollArea::vertical()
            .id_salt(("atlas-rows", id, a.section))
            .show_rows(ui, t::row_height(), rows, |ui, range| {
                for row in range {
                    let neighbor = match a.section {
                        4 | 5 => Some(a.impact.as_ref().unwrap().rows[row]),
                        1 => Some(v.incoming[row]),
                        2 => Some(v.outgoing[row]),
                        0 if inside => Some((n.children[row], 0)),
                        _ => None,
                    };
                    if let Some((next, count)) = neighbor {
                        let target = &c.nodes[next];
                        let meta = if matches!(a.section, 4 | 5) {
                            let test = if data::test_path(&c.nodes[c.file(next)].key) {
                                "Test? · "
                            } else {
                                ""
                            };
                            format!("{test}{} hop{}", count, if count == 1 { "" } else { "s" })
                        } else if count == 0 {
                            format!("{} lines", target.lines)
                        } else {
                            format!("{count} link{}", if count == 1 { "" } else { "s" })
                        };
                        ui.horizontal(|ui| {
                            if matches!(a.section, 4 | 5) && ui.small_button("Path").clicked() {
                                a.impact.as_mut().unwrap().explain(next);
                            }
                            if sidebar::data_row(
                                ui,
                                false,
                                row,
                                &target.key,
                                Some(Meta::muted(&meta)),
                            )
                            .clicked()
                            {
                                follow = Some(next);
                            }
                        });
                        continue;
                    }
                    let i = v.evidence[row];
                    let e = &idx.edges[i];
                    let location = c.location(&idx, i);
                    let place = location.map_or_else(
                        || "Unknown source".into(),
                        |(p, l)| l.map_or_else(|| p.into(), |l| format!("{p}:{l}")),
                    );
                    let color = if e.confidence == Confidence::Exact && location.is_some() {
                        t::success()
                    } else {
                        t::warning()
                    };
                    let dest = if e.confidence == Confidence::Ambiguous {
                        format!(
                            "{} (multiple matches)",
                            c.ids
                                .get(&e.callee)
                                .map_or(&e.callee, |&target| &c.nodes[target].label)
                        )
                    } else {
                        c.ids.get(&e.callee).map_or_else(
                            || e.callee.clone(),
                            |&target| format!("{}  ({})", c.nodes[target].label, e.callee),
                        )
                    };
                    let label = format!(
                        "{place}     ·     {}   {}   {dest}",
                        e.caller,
                        if e.kind == EdgeKind::Call {
                            "calls"
                        } else {
                            "imports"
                        }
                    );
                    let run = if let Some(o) = &a.runtime.overlay {
                        if e.kind != EdgeKind::Call {
                            String::new()
                        } else {
                            o.counts
                                .get(&i)
                                .map_or("Unobserved · ".into(), |n| format!("Seen {n}× · "))
                        }
                    } else {
                        String::new()
                    };
                    let meta = format!("{run}{:?}    {:?}", e.kind, e.confidence);
                    let response =
                        sidebar::data_row(ui, false, row, &label, Some(Meta::tinted(&meta, color)));
                    if location.is_some() {
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                format!("Inspect {place}"),
                            )
                        });
                    }
                    if response.on_hover_text(&label).clicked() {
                        source = location;
                    }
                }
            });
        if let Some(next) = follow {
            a.go(next);
        }
        if let Some(impact) = a
            .impact
            .as_mut()
            .filter(|v| !v.path.is_empty() && matches!(a.section, 4 | 5))
        {
            let mut open = true;
            egui::Window::new("Why could this break?").open(&mut open).default_width(560.).show(ui.ctx(),|ui|{
            ui.weak("One shortest static path. Select a connection to read the source. Name matches can be wrong.");
            ScrollArea::vertical().max_height(360.).show_rows(ui,t::row_height(),impact.path.len(),|ui,range|{
                for j in range {
                    let (from,to,i)=impact.path[j];
                    let e=&idx.edges[i];
                    let location=c.location(&idx,i);
                    let line=location.and_then(|(_,l)|l).map_or(String::new(),|n|format!(":{n}"));
                    let label=format!("{}   {}{}   {:?}   {}    ·    {:?}",j+1,c.nodes[from].label,line,e.kind,c.nodes[to].label,e.confidence);
                    if ui.link(label).on_hover_text(format!("{} to {}",c.nodes[from].key,c.nodes[to].key)).clicked(){ source=location; }
                }
            });
        });
            if !open || source.is_some() {
                impact.path.clear();
            }
        }
    }
    if let Some((p, line)) = source {
        app.selection = Some(Selection::File(p.into()));
        app.set_mode(Mode::Text);
        app.jump_line = line;
    } else if let (Some(mode), Some(selection)) = (action, sel) {
        if mode == Mode::Graph {
            app.focus_in_graph(selection);
        } else {
            app.set_mode(mode);
        }
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    #[test]
    fn camera_and_lens_survive_back_and_forward() {
        let mut a = Atlas::default();
        a.camera.scale = 1.8;
        a.drill = true;
        a.filter.exact = true;
        a.section = 4;
        let back = a.location();
        a.go(1);
        a.filter.exact = false;
        assert_eq!(a.camera.scale, 1.);
        assert!(!a.drill);
        let forward = a.location();
        a.restore_location(back);
        assert!(a.filter.exact);
        assert!(a.drill);
        assert_eq!((a.current, a.section, a.camera.scale), (0, 4, 1.8));
        a.restore_location(forward);
        assert!(!a.filter.exact);
        assert_eq!((a.current, a.section, a.camera.scale), (1, 0, 1.));
    }
}
