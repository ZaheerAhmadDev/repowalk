//! Repository-local history. Store navigation state only, never source buffers or an index.
use super::super::{Kind, Location};
use super::{egui, t, App, Mode, Page, Ui};
use crate::graph::{
    filter::{GraphLayout, GraphUiState},
    render,
};
use crate::{app::Selection, diagrams::DiagramsTab, flow::FlowState, sidebar};

#[derive(Default)]
pub(in crate::atlas) struct History {
    visits: Vec<Visit>,
    cursor: usize,
}

struct Visit {
    page: Page,
    mode: Mode,
    location: Location,
    inspector: bool,
    detail: usize,
    health: usize,
    sidebar: sidebar::Tab,
    show_sidebar: bool,
    selection: Option<Selection>,
    file: Option<String>,
    line: Option<usize>,
    reading: Option<crate::text::reader::Position>,
    diagram: DiagramsTab,
    flow: Option<Box<FlowState>>,
    trace: Option<(String, String)>,
    graph: Option<Box<GraphUiState>>,
    graph_target: Option<String>,
    edges: (bool, bool),
}

impl Visit {
    fn capture(app: &App, ctx: &egui::Context) -> Self {
        let page = app.workspace.page;
        let mode = app.mode;
        let location = app.atlas.location();
        // Atlas changes focus during a frame. Its shared selection may lag by one frame.
        let selection = if page == Page::Explore && mode == Mode::Atlas {
            app.atlas
                .catalog
                .nodes
                .get(location.id)
                .and_then(|n| match n.kind {
                    Kind::File(_) => Some(Selection::File(n.key.clone())),
                    Kind::Symbol(_) => Some(Selection::Symbol(n.key.clone())),
                    Kind::Folder => None,
                })
        } else {
            app.selection.clone()
        };
        Self {
            page,
            mode,
            location,
            selection,
            inspector: app.workspace.inspector,
            detail: app.workspace.preview.tab,
            health: app.health.section,
            sidebar: app.sidebar_tab,
            show_sidebar: app.show_sidebar,
            file: app.open_file.clone(),
            line: app.jump_line,
            reading: (mode == Mode::Text
                && !app.reader.editing
                && app
                    .reader
                    .position
                    .anchor
                    .as_ref()
                    .is_some_and(|a| Some(&a.path) == app.open_file.as_ref()))
            .then(|| app.reader.position.clone()),
            diagram: app.diagrams.tab,
            flow: (page == Page::Explore && mode == Mode::Flow).then(|| Box::new(app.flow.clone())),
            trace: app.trace.clone(),
            graph: (page == Page::Explore && mode == Mode::Graph).then(|| {
                let mut state = render::load_state(ctx);
                // Keep filters, paging and layout. A visit must never retain the built network.
                state.explorer.network = Default::default();
                state.last_sig = None;
                Box::new(state)
            }),
            graph_target: app.pending_graph_focus.clone(),
            edges: (app.edge_calls, app.edge_imports),
        }
    }

    fn same_destination(&self, next: &Self) -> bool {
        if self.page != next.page {
            return false;
        }
        if self.page == Page::Health {
            return self.health == next.health;
        }
        if self.page != Page::Explore {
            return true;
        }
        if self.mode != next.mode {
            return false;
        }
        match self.mode {
            Mode::Atlas => self.location.id == next.location.id,
            Mode::Flow => self.flow.as_ref().map(|f| f.tab) == next.flow.as_ref().map(|f| f.tab),
            Mode::Graph => {
                let identity = |visit: &Self| {
                    visit.graph.as_ref().map(|g| {
                        let focus = visit.graph_target.clone().or_else(|| match g.layout {
                            GraphLayout::Connections => g.explorer.focus(),
                            _ => g.focus_target.clone(),
                        });
                        (g.layout, focus)
                    })
                };
                // Connection clicks update the center first. The graph interaction
                // pass relays the shared selection on the following frame.
                let graph = identity(self);
                graph == identity(next)
                    && (matches!(graph, Some((GraphLayout::Connections, Some(_))))
                        || self.selection == next.selection)
            }
            Mode::Diagrams => self.diagram == next.diagram && self.selection == next.selection,
            Mode::Text | Mode::Read => {
                self.file == next.file
                    && self.selection == next.selection
                    && (next.line.is_none() || self.line == next.line)
                    && match (&self.reading, &next.reading) {
                        (Some(a), Some(b)) => a.anchor == b.anchor,
                        _ => true,
                    }
            }
        }
    }

    fn restore(&self, app: &mut App, ctx: &egui::Context) {
        if self.page == Page::Explore && matches!(self.mode, Mode::Text | Mode::Read) {
            if let Some(file) = &self.file {
                app.goto_file(file.clone(), self.line, None);
                app.reader.editing = self.mode == Mode::Text
                    && self.reading.is_none()
                    && app.dirty_edits.contains(file);
                if let Some(pos) = &self.reading {
                    app.reader.position = pos.clone();
                    app.reader.restore = true;
                    app.reader.editing = false;
                    app.jump_line = None;
                }
            }
        }
        app.workspace.page = self.page;
        app.mode = self.mode;
        app.health.section = self.health;
        app.atlas.restore_location(self.location);
        app.atlas.expanded = false;
        app.workspace.inspector = self.inspector;
        app.workspace.preview.tab = self.detail;
        app.selection = self.selection.clone();
        app.sidebar_tab = self.sidebar;
        app.show_sidebar = self.show_sidebar;
        app.diagrams.tab = self.diagram;
        if let Some(flow) = &self.flow {
            app.flow = (**flow).clone();
            app.flow.playback.playing = false;
            app.trace = self.trace.clone();
        }
        app.pending_graph_focus = self.graph_target.clone();
        if let Some(graph) = &self.graph {
            let current = render::load_state(ctx);
            let mut target = (**graph).clone();
            // Reuse the current cache only when its build signature still matches.
            target.explorer.network = current.explorer.network;
            target.last_sig = current.last_sig;
            (app.edge_calls, app.edge_imports) = self.edges;
            render::save_state(ctx, target);
        }
        if let Some(tab) = app.tabs.get_mut(app.active_tab) {
            tab.mode = self.mode;
            tab.diagrams = self.diagram;
        }
    }
}

impl History {
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.visits.is_empty()
    }
    fn record(&mut self, mut next: Visit) {
        if let Some(last) = self.visits.get_mut(self.cursor) {
            if last.same_destination(&next) {
                next.line = next.line.or(last.line);
                *last = next;
                return;
            }
            self.visits.truncate(self.cursor + 1);
        }
        if self.visits.len() >= 100 {
            self.visits.remove(0);
        }
        self.visits.push(next);
        self.cursor = self.visits.len() - 1;
    }
}

pub fn record(app: &mut App, ctx: &egui::Context) {
    if app.index.is_some() && (app.mode != Mode::Text || app.reader.drag_start.is_none()) {
        let next = Visit::capture(app, ctx);
        app.workspace.history.record(next);
    }
}

pub(in crate::atlas) fn visit(app: &mut App, index: usize, ctx: &egui::Context) {
    let mut history = std::mem::take(&mut app.workspace.history);
    if let Some(v) = history.visits.get(index) {
        v.restore(app, ctx);
        history.cursor = index;
    }
    app.workspace.history = history;
}

pub(super) fn controls(ui: &mut Ui, app: &mut App) {
    let h = &app.workspace.history;
    let cursor = h.cursor;
    let back = cursor > 0;
    let forward = cursor + 1 < h.visits.len();
    let shortcut = |key| {
        !ui.ctx().egui_wants_keyboard_input()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, key))
    };
    let left = shortcut(egui::Key::ArrowLeft);
    let right = shortcut(egui::Key::ArrowRight);
    let wide = ui.available_width() > 860.;
    let b = ui
        .add_enabled(back, egui::Button::new(if wide { "Back" } else { "←" }))
        .on_hover_text("Back (Alt+Left)");
    let f = ui
        .add_enabled(
            forward,
            egui::Button::new(if wide { "Forward" } else { "→" }),
        )
        .on_hover_text("Forward (Alt+Right)");
    if back && (left || b.clicked()) {
        visit(app, cursor - 1, ui.ctx())
    }
    if forward && (right || f.clicked()) {
        visit(app, cursor + 1, ui.ctx())
    }
}

// A visit is an exploration step, not necessarily a verified call edge.
pub(in crate::atlas) fn trail(ui: &mut Ui, h: &History, catalog: &super::Catalog) -> Option<usize> {
    let mut path = Vec::new();
    let mut last = None;
    for (position, v) in h.visits.iter().enumerate().take(h.cursor + 1) {
        if v.page != Page::Explore || v.mode != Mode::Atlas {
            continue;
        }
        if let Some(node) = catalog.nodes.get(v.location.id) {
            if !matches!(node.kind, Kind::Folder) {
                // Coming back from a diagram or source view can revisit the
                // same caller. Keep its newest visit without duplicating it.
                if last == Some(v.location.id) {
                    path.pop();
                }
                path.push((position, node));
                last = Some(v.location.id);
            }
        }
    }
    if path.len() < 2 {
        return None;
    }
    let mut target = None;
    ui.push_id("inspection-trail", |ui| {
        ui.horizontal(|ui| {
            ui.menu_button(format!("Trail · {}", path.len()), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(t::row_height() * 10.)
                    .show(ui, |ui| {
                        for &(index, node) in path.iter().rev() {
                            if ui
                                .selectable_label(index == h.cursor, &node.label)
                                .on_hover_text(&node.key)
                                .clicked()
                            {
                                target = Some(index);
                                ui.close();
                            }
                        }
                    });
            })
            .response
            .on_hover_text(
                "Visited locations, newest first. These are navigation steps, not confirmed calls.",
            );
            let n = if ui.available_width() > 336. { 3 } else { 2 };
            let visible = &path[path.len().saturating_sub(n)..];
            let width =
                (ui.available_width() / visible.len() as f32 - t::space_2()).max(t::space_6());
            for &(index, node) in visible {
                if ui
                    .add_sized(
                        [width, t::row_height()],
                        egui::Button::selectable(index == h.cursor, &node.label).truncate(),
                    )
                    .on_hover_text(&node.key)
                    .clicked()
                {
                    target = Some(index);
                }
            }
        });
    });
    target
}
