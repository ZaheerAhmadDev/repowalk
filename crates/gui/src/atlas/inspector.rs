//! A single read-only preview. Replacing the receiver detaches an old request.
use super::{t, App, Kind, Mode, Selection};
use eframe::egui::{self, ScrollArea, Ui};
use std::{io::Read, sync::mpsc};

#[derive(Default)]
pub(super) struct Preview {
    path: String,
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    source: String,
    offsets: Vec<usize>,
    selected: Option<usize>,
    error: Option<String>,
    pub(super) tab: usize,
    tests_only: bool,
    markers: std::collections::HashMap<usize, usize>,
    markers_for: Option<super::Filter>,
}

impl Preview {
    pub(super) fn summary(&mut self) {
        self.tab = 1;
    }
    fn set(&mut self, source: String) {
        self.offsets = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        self.source = source;
        self.selected = None;
    }
}

pub fn panel(ui: &mut Ui, app: &mut App) {
    if !app.workspace.inspector || app.mode != Mode::Atlas {
        return;
    }
    let c = app.atlas.catalog.clone();
    let id = app.atlas.current;
    let Some(n) = c.nodes.get(id) else { return };
    if n.kind == Kind::Folder {
        return;
    }
    let Some(idx) = app.index.clone() else { return };
    let file = c.file(id);
    let path = &c.nodes[file].key;
    let v = app.atlas.view(&idx);
    let mut jump = None;
    let p = &mut app.workspace.preview;
    let mut revisit = None;
    if p.path != *path {
        *p = Preview {
            path: path.clone(),
            tab: p.tab,
            tests_only: p.tests_only,
            ..Default::default()
        };
        if let Some(text) = app.editor_buffers.get(path) {
            p.set(text.clone());
        } else if let Some(root) = app.repo.clone() {
            let rel = path.clone();
            let (tx, rx) = mpsc::channel();
            p.pending = Some(rx);
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let read = || -> std::io::Result<String> {
                    let root = root.canonicalize()?;
                    let full = root.join(rel).canonicalize()?;
                    if !full.starts_with(root) || !full.is_file() {
                        return Err(std::io::Error::other(
                            "Outside the repository or unavailable",
                        ));
                    }
                    let mut text = String::new();
                    std::fs::File::open(full)?
                        .take(4_194_305)
                        .read_to_string(&mut text)?;
                    if text.len() > 4_194_304 {
                        return Err(std::io::Error::other(
                            "Open the file in Text to read more than 4 MiB.",
                        ));
                    }
                    Ok(text)
                };
                let _ = tx.send(read().map_err(|e| e.to_string()));
                ctx.request_repaint();
            });
        }
    }
    if let Some(result) = p.pending.as_ref().and_then(|rx| rx.try_recv().ok()) {
        p.pending = None;
        match result {
            Ok(text) => p.set(text),
            Err(e) => p.error = Some(e),
        }
    }
    let range = match n.kind {
        Kind::Symbol(i) => idx.symbols[i].start_line..=idx.symbols[i].end_line,
        _ => 0..=0,
    };
    let mut focus = None;
    let mut open = false;
    let mut close = false;
    let width = (ui.available_width() * 0.43).max(220.);
    egui::Panel::right("inspector")
        .resizable(true)
        .frame(
            egui::Frame::new()
                .fill(t::surface_e0())
                .stroke((1., t::border_strong()))
                .inner_margin(t::space_2()),
        )
        .min_size(width.min(320.))
        .max_size(width)
        .default_size(width.min(420.))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.heading("Inspector");
                if ui.button("Edit file").clicked() {
                    open = true;
                }
                if ui.button("Close").clicked() {
                    close = true;
                }
            });
            ui.add(egui::Label::new(path).truncate())
                .on_hover_text(path);
            revisit = super::workspace::history::trail(ui, &app.workspace.history, &c);
            if app.dirty_edits.contains(path) {
                ui.colored_label(t::warning(), "Unsaved buffer · symbols reflect the index");
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().button_padding.x = t::space_1();
                for (i, label) in ["Source", "Summary", "Used by", "Uses", "Impact", "Run"]
                    .iter()
                    .enumerate()
                {
                    ui.selectable_value(&mut p.tab, i, *label);
                }
                ui.selectable_value(&mut p.tab, 6, "Ask")
                    .on_hover_text("Pin an offline explanation and an editable draft here");
            });
            ui.separator();
            if p.tab == 6 {
                if let Some((file, line)) = app.atlas.assistant.panel(ui, &c, &idx, id, &v) {
                    if let Some(&target) = c.ids.get(&file) {
                        jump = Some((c.nodes[target].key.as_str(), Some(line)));
                    }
                }
                return;
            }
            if p.tab != 0 {
                match details(ui, &mut app.atlas, &c, &idx, &v, p) {
                    Some(Action::Read(file, line)) => jump = Some((file, line)),
                    Some(Action::Focus(next)) => focus = Some(next),
                    None => {}
                }
                return;
            }
            let syntax = crate::text::editor::editor_language(path);
            let editor = egui_code_editor::CodeEditor::default()
                .with_fontsize(t::FONT_SMALL)
                .with_theme(crate::text::editor::code_theme())
                .with_numlines(false);
            if p.markers_for != Some(app.atlas.filter) {
                p.markers = c.call_markers(&idx, file, app.atlas.filter);
                p.markers_for = Some(app.atlas.filter);
            }
            if let Some(e) = &p.error {
                ui.colored_label(t::warning(), e);
                return;
            }
            if p.pending.is_some() {
                ui.spinner();
                return;
            }
            ui.weak("Select a line to focus its symbol. × counts matching call sites.");
            let h = t::row_height();
            let mut scroll = ScrollArea::both()
                .id_salt(("source", file))
                .auto_shrink([false, false]);
            ui.spacing_mut().item_spacing.y = 0.;
            if p.selected != Some(id) {
                p.selected = Some(id);
                scroll = scroll.vertical_scroll_offset(range.start().saturating_sub(4) as f32 * h);
            }
            scroll.show_rows(ui, h, p.offsets.len(), |ui, rows| {
                for i in rows {
                    let line = i + 1;
                    let code = p.source
                        [p.offsets[i]..p.offsets.get(line).copied().unwrap_or(p.source.len())]
                        .trim_end();
                    let snippet = if code.len() > 2048 {
                        format!("{}…", &code[..code.floor_char_boundary(2048)])
                    } else {
                        code.to_owned()
                    };
                    let marker = p
                        .markers
                        .get(&line)
                        .map(|n| format!("{n}×"))
                        .unwrap_or_default();
                    let row = format!("{marker:>3} {line:>3}  {snippet}");
                    let text =
                        egui_code_editor::highlighting::highlight(ui.ctx(), &editor, &row, &syntax)
                            .0;
                    let row_action = ui
                        .add(
                            egui::Button::selectable(range.contains(&line), text)
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .min_size(egui::vec2(ui.available_width().min(200.), h)),
                        )
                        .on_hover_text("Double-click to read this line in Code");
                    if row_action.double_clicked() {
                        jump = Some((path, Some(line)));
                    } else if row_action.clicked() {
                        focus = Some(
                            c.nodes[file]
                                .children
                                .iter()
                                .copied()
                                .filter(|&child| {
                                    let Kind::Symbol(i) = c.nodes[child].kind else {
                                        return false;
                                    };
                                    let sym = &idx.symbols[i];
                                    (sym.start_line..=sym.end_line).contains(&line)
                                })
                                .min_by_key(|&child| c.nodes[child].lines)
                                .unwrap_or(file),
                        );
                    }
                }
            });
        });
    if let Some(index) = revisit {
        super::workspace::history::visit(app, index, ui.ctx());
        return;
    }
    if close {
        app.workspace.inspector = false;
    }
    if let Some(target) = focus {
        app.atlas.go(target);
    }
    if let Some((file, line)) = jump {
        app.selection = Some(Selection::File(file.into()));
        app.set_mode(Mode::Text);
        app.jump_line = line;
    } else if open {
        app.selection = Some(if matches!(n.kind, Kind::Symbol(_)) {
            Selection::Symbol(n.key.clone())
        } else {
            Selection::File(path.clone())
        });
        app.set_mode(Mode::Text);
    }
}

enum Action<'a> {
    Read(&'a str, Option<usize>),
    Focus(usize),
}

fn details<'a>(
    ui: &mut Ui,
    a: &mut super::Atlas,
    c: &'a super::Catalog,
    idx: &super::Index,
    v: &super::View,
    p: &mut Preview,
) -> Option<Action<'a>> {
    let id = a.current;
    let n = &c.nodes[id];
    let mut action = None;
    if p.tab != 5 {
        ui.weak("Uses the active map filters.");
    }
    match p.tab {
        1 => {
            ScrollArea::vertical()
                .id_salt(("facts", id))
                .show(ui, |ui| {
                    ui.heading(&n.label);
                    if let Kind::Symbol(i) = n.kind {
                        let sym = &idx.symbols[i];
                        ui.label(format!(
                            "{:?} · Lines {}–{}",
                            sym.kind, sym.start_line, sym.end_line
                        ));
                        if !sym.signature.is_empty() {
                            ui.code(&sym.signature);
                        }
                        if !sym.doc.is_empty() {
                            ui.label(&sym.doc);
                        }
                    } else {
                        ui.label(format!("{} lines · {} symbols", n.lines, n.children.len()));
                    }
                    ui.separator();
                    ui.strong("Static evidence");
                    ui.label(format!(
                        "Incoming {} · Outgoing {}",
                        v.incoming.len(),
                        v.outgoing.len()
                    ));
                    ui.label(format!(
                        "Exact {} · By name {} · Incomplete {}",
                        v.exact,
                        v.evidence.len() - v.exact - v.incomplete,
                        v.incomplete
                    ));
                    ui.weak("Name matches are inferred. Missing links can hide dependencies.");
                    if ui.button("Show map evidence").clicked() {
                        a.section = 0;
                    }
                });
        }
        2 | 3 => {
            let incoming = p.tab == 2;
            let links = if incoming { &v.incoming } else { &v.outgoing };
            if links.is_empty() {
                ui.weak("No matching neighbors.");
            }
            ScrollArea::vertical()
                .id_salt(("neighbors", id, incoming))
                .show_rows(ui, t::row_height(), links.len(), |ui, range| {
                    for &(next, count) in &links[range] {
                        let (edge, _) = v.links[&(incoming, next)];
                        ui.horizontal(|ui| {
                            if let Some((file, line)) = c.location(idx, edge) {
                                let label = line.map_or("File".into(), |n| format!("L{n}"));
                                if ui
                                    .link(label)
                                    .on_hover_text(format!(
                                        "Open one supporting site in {file} · {:?}",
                                        idx.edges[edge].confidence
                                    ))
                                    .clicked()
                                {
                                    action = Some(Action::Read(file, line));
                                }
                            }
                            let node = &c.nodes[next];
                            let display = format!("{}  ·  {count}  ·  {}", node.label, node.key);
                            if ui
                                .add(egui::Button::new(&display).frame(false).truncate())
                                .on_hover_text(display)
                                .clicked()
                            {
                                action = Some(Action::Focus(next));
                            }
                        });
                    }
                });
        }
        4 => {
            if a.impact.as_ref().is_none_or(|list| list.root != id) {
                a.impact = Some(c.impact(idx, id, a.filter));
            }
            let list = a.impact.as_mut().unwrap();
            ui.strong(format!(
                "Dependents {} · Possible test files {}",
                list.rows.len(),
                list.tests
            ));
            ui.checkbox(&mut p.tests_only, "Tests only");
            ui.weak("Test names and dependency paths suggest associations. Execution is unknown.");
            let rows = if p.tests_only {
                &list.test_rows
            } else {
                &list.rows
            };
            let mut explain = None;
            ScrollArea::vertical()
                .id_salt(("affected", id, p.tests_only))
                .show_rows(ui, t::row_height(), rows.len(), |ui, range| {
                    for &(next, hops) in &rows[range] {
                        ui.horizontal(|ui| {
                            if ui.small_button("Path").clicked() {
                                explain = Some(next);
                            }
                            let label = format!("Depth {hops}  ·  {}", c.nodes[next].key);
                            if ui
                                .add(egui::Button::new(&label).frame(false).truncate())
                                .on_hover_text(format!("{hops} steps to {}", n.label))
                                .clicked()
                            {
                                action = Some(Action::Focus(next));
                            }
                        });
                    }
                });
            if let Some(next) = explain {
                list.explain(next);
                a.section = if matches!(n.kind, Kind::Symbol(_)) {
                    5
                } else {
                    4
                };
            }
        }
        _ => {
            if let Some(data) = &a.runtime.coverage {
                let path = &c.nodes[c.file(id)].key;
                ui.strong("Line coverage · LCOV");
                ui.weak("Counts are reported by the imported file. Zero means no hit in that record. Omitted lines are unknown.");
                let all = data.files.get(path).map(Vec::as_slice).unwrap_or_default();
                let rows = if let Kind::Symbol(i) = n.kind {
                    let s = &idx.symbols[i];
                    &all[all.partition_point(|m| m.line < s.start_line)
                        ..all.partition_point(|m| m.line <= s.end_line)]
                } else {
                    all
                };
                if rows.is_empty() {
                    ui.weak("No measurements for this selection.");
                }
                let max = if a.runtime.overlay.is_some() {
                    ui.available_height() * 0.38
                } else {
                    ui.available_height()
                };
                ScrollArea::vertical()
                    .id_salt(("coverage", id))
                    .auto_shrink([false, true])
                    .max_height(max)
                    .show_rows(ui, t::row_height(), rows.len(), |ui, range| {
                        for row in &rows[range] {
                            let ink = if row.hits > 0 {
                                t::success()
                            } else {
                                t::warning()
                            };
                            let text = format!(
                                "L{}    {}×    {}",
                                row.line,
                                row.hits,
                                row.test.as_deref().unwrap_or("Test unknown")
                            );
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new(&text).color(ink))
                                        .truncate(),
                                )
                                .on_hover_text(text)
                                .clicked()
                            {
                                action = Some(Action::Read(path, Some(row.line)));
                            }
                        }
                    });
                if a.runtime.overlay.is_none() {
                    return action;
                }
                ui.separator();
            }
            let Some(run) = &a.runtime.overlay else {
                ui.weak("No run loaded. Use Runtime on the map to import a call trace.");
                return None;
            };
            ui.strong(format!("{} · {}", run.run, run.revision));
            ui.label(format!(
                "Reported test · {}",
                run.test.as_deref().unwrap_or("Unknown")
            ));
            ui.label(format!("Matching call sites {}", v.observed.len()));
            ui.weak("Recorded calls under the active map filters. Call traces cannot establish line coverage.");
            ScrollArea::vertical().id_salt(("observed", id)).show_rows(
                ui,
                t::row_height(),
                v.observed.len(),
                |ui, range| {
                    for &edge in &v.observed[range] {
                        if let Some((file, line)) = c.location(idx, edge) {
                            let label = format!(
                                "{}×   {file}:{}   ·   {}",
                                run.counts[&edge], idx.edges[edge].line, idx.edges[edge].caller
                            );
                            if ui
                                .add(egui::Button::new(&label).frame(false).truncate())
                                .on_hover_text(label)
                                .clicked()
                            {
                                action = Some(Action::Read(file, line));
                            }
                        }
                    }
                },
            );
        }
    }

    action
}
