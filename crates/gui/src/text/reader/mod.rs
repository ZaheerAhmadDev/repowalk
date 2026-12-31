//! One source of truth for Code, Edit and jumps from the graph.
use crate::{
    app::{App, Mode, Selection},
    theme as t,
};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::{
    model::{Index, Symbol},
    reader::{slice::Direction, Anchor, Document, Report},
};
use std::{ops::Range, sync::Arc};

mod details;
mod explain;
pub(crate) use explain::Draft;
mod outline;
mod paths;
mod run;
mod slice;
mod source;
pub(crate) mod trail;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Pane {
    #[default]
    Line,
    Values,
    Function,
    Outline,
    Paths,
    Run,
    Trail,
}

#[derive(Default, Clone)]
pub(crate) struct Position {
    pub(crate) anchor: Option<Anchor>,
    pub(crate) line: usize,
    level: usize,
    scroll: egui::Vec2,
    pane: Pane,
    folded: Vec<Range<usize>>,
    pin: Option<Arc<(String, String)>>,
    hidden: bool,
}

#[derive(Default)]
pub struct Reader {
    pub(crate) position: Position,
    pub(crate) restore: bool,
    pub editing: bool,
    cached: Option<Arc<Document>>,
    parsing: Option<std::sync::mpsc::Receiver<Document>>,
    report: Report,
    field_state: Option<repowalk_core::reader::state::State>,
    slice: Option<slice::View>,
    baseline: Option<slice::View>,
    verified: Option<Anchor>,
    scenario: paths::Scenario,
    query: String,
    outline_query: String,
    filter: usize,
    top_line: usize,
    note: String,
    resume: Option<trail::Mark>,
    pending: Option<ArgumentJump>,
    reveal: bool,
    pub(crate) drag_start: Option<usize>,
    peek: Option<(String, String)>,
    message: String,
    visible: Vec<usize>,
    outline: Vec<usize>,
    last: Option<Anchor>,
}
impl Reader {
    pub fn invalidate(&mut self) {
        self.baseline = None;
        self.clear_slice();
        self.cached = None;
        self.parsing = None;
        self.peek = None;
        self.last = None;
    }
    fn select(&mut self, doc: &Document, byte: usize, reveal: bool) {
        self.position.anchor = Some(doc.anchor(byte..byte));
        self.position.line = doc.line(byte);
        self.position.level = 0;
        self.peek = None;
        self.reveal = reveal;
    }
    fn line(&mut self, doc: &Document, src: &str, line: usize) {
        let row = doc.row(src, line.clamp(1, doc.starts.len()));
        let code = &src[row.clone()];
        self.select(doc, row.start + code.len() - code.trim_start().len(), true);
    }
    fn prepare(&mut self, doc: &Document, src: &str) {
        if self.baseline.as_ref().is_some_and(|a| !a.matches(doc)) {
            self.baseline = None;
        }
        if self
            .slice
            .as_ref()
            .is_some_and(|view| !view.at(&self.position))
            || self.position.pane != Pane::Values
            || self.position.hidden
            || self.position.level != 0
        {
            self.clear_slice();
        }
        if self.last != self.position.anchor {
            let byte = self.position.anchor.as_ref().unwrap().range.start;
            self.report = doc.report(src, byte);
            self.field_state = None;
            let manual = self.position.anchor.as_ref().unwrap().range.clone();
            if !manual.is_empty() {
                self.report
                    .levels
                    .retain(|r| r.start <= manual.start && r.end >= manual.end && r != &manual);
                self.report.levels.insert(0, manual);
            }
            self.last = self.position.anchor.clone();
        }
        if self.position.pane == Pane::Paths {
            self.scenario.prepare(doc, &self.report);
        }
    }

    // Moving the selection rarely changes which rows exist. Only remap rows
    // when a fold changes, a new document loads, or history restores its folds.
    fn prepare_rows(&mut self, doc: &Document) {
        if let Some(slice) = &self.slice {
            if self.visible.is_empty() {
                self.visible.clone_from(&slice.evidence.lines);
            }
            return;
        }
        let line = self.position.line;
        let before = self.position.folded.len();
        self.position.folded.retain(|r| !r.contains(&line));
        if self.restore || self.visible.is_empty() || self.position.folded.len() != before {
            if self.position.folded.is_empty() {
                self.visible = (1..=doc.starts.len()).collect();
                return;
            }
            self.position.folded.sort_by_key(|r| r.start);
            let mut folds = self.position.folded.iter().peekable();
            let mut end = 0;
            self.visible = (1..=doc.starts.len())
                .filter(|&line| {
                    while let Some(r) = folds.next_if(|r| r.start <= line) {
                        end = end.max(r.end);
                    }
                    line >= end
                })
                .collect();
        }
    }
    fn search(&mut self, doc: &Document, src: &str, reverse: bool) {
        if self.query.is_empty() {
            return;
        }
        let b = self.position.anchor.as_ref().unwrap().range.start;
        let next = src[b..].chars().next().map_or(b, |c| b + c.len_utf8());
        let hit = if reverse {
            src[..b]
                .rfind(&self.query)
                .or_else(|| src.rfind(&self.query))
        } else {
            src[next..]
                .find(&self.query)
                .map(|at| next + at)
                .or_else(|| src.find(&self.query))
        };
        if let Some(at) = hit {
            self.select(doc, at, true);
            self.message.clear()
        } else {
            self.message = "No match in this file".into()
        }
    }
}

pub fn ui(ui: &mut Ui, app: &mut App) {
    let Some(path) = app
        .open_file
        .clone()
        .filter(|path| app.editor_buffers.contains_key(path))
    else {
        super::editor::ui(ui, app);
        return;
    };
    if app.reader.editing {
        if ui.button("Return to Code").clicked() {
            app.reader.editing = false;
            app.reader.invalidate();
        }
        super::explain_strip(ui, app);
        super::editor::ui(ui, app);
        return;
    }
    let Some(idx) = app.index.clone() else { return };
    let mut reader = std::mem::take(&mut app.reader);
    let src = &app.editor_buffers[&path];
    if reader.cached.as_ref().is_none_or(|d| d.path != path) {
        reader.parsing = None;
        reader.drag_start = None;
        if src.len() > 128 * 1024 {
            reader.cached = Some(Arc::new(Document::plain(&path, src)));
            let (tx, rx) = std::sync::mpsc::channel();
            reader.parsing = Some(rx);
            let (file, buffer, ctx) = (path.clone(), src.clone(), ui.ctx().clone());
            std::thread::spawn(move || {
                if tx.send(Document::parse(&file, &buffer)).is_ok() {
                    ctx.request_repaint();
                }
            });
        } else {
            reader.cached = Some(Arc::new(Document::parse(&path, src)));
        }
        reader.outline = idx
            .symbols
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (s.file == path).then_some(i))
            .collect();
        reader.outline.sort_by_key(|&i| idx.symbols[i].start_line);
        reader.last = None;
        reader.visible.clear();
        reader.peek = None;
    }
    if let Some(worker) = &reader.parsing {
        match worker.try_recv() {
            Ok(parsed) => {
                if reader
                    .cached
                    .as_ref()
                    .is_some_and(|d| d.version == parsed.version && d.path == parsed.path)
                {
                    reader.cached = Some(Arc::new(parsed));
                    reader.last = None;
                    reader.scenario = Default::default();
                }
                reader.parsing = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ui.weak("Reading source · building syntax details…");
            }
            Err(_) => {
                reader.message = "Syntax unavailable. Plain source remains readable.".into();
                reader.parsing = None;
            }
        }
    }
    let d = reader.cached.clone().unwrap();
    let old = reader.position.anchor.as_ref();
    let same = old.is_some_and(|a| a.path == path);
    if !same || old.is_some_and(|a| a.version != d.version) {
        let line = if same {
            reader.message = "Buffer changed · check the new selection".into();
            reader.position.line
        } else {
            1
        };
        reader.position.folded.clear();
        reader.restore = false;
        reader.line(&d, src, line);
    }
    let mut binding = None;
    let mut trace = None;
    if let Some(stop) = reader.resume.take() {
        reader.pending = None;
        stop.restore(&mut reader, &d, src);
        app.jump_line = None;
    } else if let Some(jump) = reader.pending.take() {
        binding = jump.binding.clone();
        trace = reader.follow_argument(&d, jump);
        app.jump_line = None;
    } else if let Some(line) = app.jump_line.take() {
        reader.line(&d, src, line);
    }
    reader.prepare(&d, src);
    if let Some((origin, direction, evidence)) = trace {
        reader.apply_slice(direction, evidence, Some(origin));
        if let Some(view) = reader.slice.as_mut() {
            view.binding = binding;
        }
    }
    let before = reader.position.anchor.clone();
    let mut action = Action::None;
    reader.header(ui, &d, src, &idx, &mut action);
    reader.prepare(&d, src);
    if reader.position.pane == Pane::Run && !reader.position.hidden {
        app.atlas.runtime_controls(ui, &idx);
    }
    let small = ui.available_width() < 690.;
    // A bottom panel can consume the whole viewport after the header wraps.
    // Stack two bounded regions so the source stays visible and details scroll into view.
    if small && !reader.position.hidden && ui.available_height() < 340. {
        ScrollArea::vertical()
            .id_salt("compact-code")
            .show(ui, |ui| {
                let mut height = 144.;
                if reader.position.pin.is_some() {
                    height += 140.;
                }
                if reader.peek.is_some() {
                    height += 160.;
                }
                ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
                    reader.source(ui, &d, src);
                });
                egui::Frame::new()
                    .fill(t::surface_e1())
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_height(220.);
                        reader.details(ui, &d, src, app, &idx, &mut action);
                    });
            });
    } else if !reader.position.hidden {
        let panel = if small {
            egui::Panel::bottom("code-detail-bottom")
                .default_size(186.)
                .min_size(96.)
        } else {
            egui::Panel::right("code-detail")
                .default_size(305.)
                .min_size(245.)
                .max_size(ui.available_width() * 0.47)
        };
        panel
            .resizable(true)
            .frame(egui::Frame::new().fill(t::surface_e1()).inner_margin(12))
            .show(ui, |ui| {
                reader.details(ui, &d, src, app, &idx, &mut action);
            });
        reader.source(ui, &d, src);
    } else {
        reader.source(ui, &d, src);
    }
    if before != reader.position.anchor {
        if let Some(i) = reader.symbol(&idx) {
            app.selection = Some(Selection::Symbol(idx.symbols[i].id.clone()));
        } else {
            app.selection = Some(Selection::File(path.clone()))
        }
    }
    match action {
        Action::Lineage => {
            let selected = reader.selected();
            let line = d.line(selected.start);
            let row = d.row(src, line);
            let column = selected.start - row.start + 1;
            if !app.analysis.as_deref().is_some_and(|a| {
                app.atlas
                    .finder
                    .trace_local(a, &d.path, line, column, &src[selected], &src[row])
            }) {
                reader.message =
                    "No unique indexed use here. Select a read or refresh the index.".into();
            }
        }
        Action::Ask(scope) => app
            .atlas
            .assistant
            .prepare_source(reader.draft(&d, src, scope)),
        Action::Mark(mark) => {
            app.workspace.stops().push(mark);
            reader.message = "Added to Saved · Reading trail".into()
        }
        Action::Saved => app.workspace.page = crate::atlas::workspace::Page::Saved,
        Action::None => {}
        Action::Summary => app.set_mode(Mode::Read),
        Action::Edit => {
            reader.editing = true;
            app.jump_line = Some(reader.position.line)
        }
        Action::Graph => {
            if let Some(sel) = app.selection.clone() {
                app.focus_in_graph(sel)
            }
        }
        Action::Open(file, line, jump) => {
            app.goto_file(file.clone(), Some(line), Some(Selection::File(file)));
            app.set_mode(Mode::Text);
            app.jump_line = Some(line);
            reader.pending = jump;
        }
    }
    app.reader = reader;
}
/// A target byte is meaningful only in the exact buffer used to pair the call.
struct ArgumentJump {
    binding: Option<Anchor>,
    parameter: Anchor,
    trace: Option<(String, Direction, repowalk_core::reader::slice::Slice)>,
}

enum Action {
    Ask(explain::Context),
    Lineage,
    Mark(trail::Mark),
    Saved,
    None,
    Edit,
    Summary,
    Graph,
    Open(String, usize, Option<ArgumentJump>),
}

impl Reader {
    fn symbol(&self, idx: &Index) -> Option<usize> {
        self.outline
            .iter()
            .copied()
            .filter(|&i| {
                let s = &idx.symbols[i];
                (s.start_line..=s.end_line).contains(&self.position.line)
            })
            .min_by_key(|&i| {
                idx.symbols[i]
                    .end_line
                    .saturating_sub(idx.symbols[i].start_line)
            })
    }
    fn header(&mut self, ui: &mut Ui, d: &Document, src: &str, idx: &Index, action: &mut Action) {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(6.);
            if ui
                .selectable_label(self.position.pane == Pane::Outline, "Outline")
                .clicked()
            {
                self.position.pane = Pane::Outline;
                self.position.hidden = false
            }
            if ui.button("Summary").clicked() {
                *action = Action::Summary
            }
            if ui.button("Locate in graph").clicked() {
                *action = Action::Graph
            }
            if ui.button("Edit").clicked() {
                *action = Action::Edit
            }
            if ui
                .button(if self.position.hidden {
                    "Details"
                } else {
                    "Focus"
                })
                .clicked()
            {
                self.position.hidden = !self.position.hidden
            }
            let input = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Find in file")
                    .desired_width(118.),
            );
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
                input.request_focus();
            }
            if input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.search(d, src, false);
                input.request_focus();
            }
            if !self.query.is_empty() && ui.small_button("Prev").clicked() {
                self.search(d, src, true)
            }
            if !self.query.is_empty() && ui.small_button("Next").clicked() {
                self.search(d, src, false)
            }
        });
        if !self.message.is_empty() {
            ui.horizontal(|ui| {
                ui.colored_label(t::warning(), &self.message);
                if ui.small_button("Dismiss").clicked() {
                    self.message.clear()
                }
            });
        }
        t::separator(ui);
        ui.horizontal(|ui| {
            ui.colored_label(t::accent(), format!("L{}", self.position.line));
            let s = self.symbol(idx).map(|i| &idx.symbols[i]);
            if let Some(sym) = s.filter(|s| s.end_line > s.start_line) {
                let range = sym.start_line + 1..sym.end_line + 1;
                let folded = self.position.folded.contains(&range);
                if ui
                    .small_button(if folded { "Expand" } else { "Fold" })
                    .clicked()
                {
                    if folded {
                        self.position.folded.retain(|r| r != &range)
                    } else {
                        self.position.folded.push(range);
                        self.line(d, src, sym.start_line);
                    }
                    self.visible.clear();
                }
            }
            if !self.position.folded.is_empty() && ui.small_button("Unfold all").clicked() {
                self.position.folded.clear();
                self.visible.clear();
            }
            let label = s.map_or(d.path.as_str(), |s| s.signature.as_str());
            ui.add(
                egui::Label::new(RichText::new(label).monospace().color(t::text_secondary()))
                    .truncate(),
            )
            .on_hover_text(label);
        });
    }
}
