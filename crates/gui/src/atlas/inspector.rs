//! A single read-only preview. Replacing the receiver detaches an old request.
use super::{t, App, Kind, Mode, Selection};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use std::{io::Read, sync::mpsc};

#[derive(Default)]
pub(super) struct Preview {
    path: String,
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    source: String,
    offsets: Vec<usize>,
    selected: Option<usize>,
    error: Option<String>,
}

impl Preview {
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
    let p = &mut app.workspace.preview;
    if p.path != *path {
        *p = Preview {
            path: path.clone(),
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
        .min_size(width.min(320.))
        .max_size(width)
        .default_size(width.min(420.))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading("Source");
                if ui.button("Edit file").clicked() {
                    open = true;
                }
                if ui.button("Close").clicked() {
                    close = true;
                }
            });
            ui.add(egui::Label::new(path).truncate());
            if app.dirty_edits.contains(path) {
                ui.colored_label(t::warning(), "Unsaved buffer · symbols reflect the index");
            }
            if let Some(e) = &p.error {
                ui.colored_label(t::warning(), e);
                return;
            }
            if p.pending.is_some() {
                ui.spinner();
                return;
            }
            ui.weak("Select a line to focus its enclosing symbol.");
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
                    let text = RichText::new(format!("{line:4}  {code}"))
                        .monospace()
                        .size(t::FONT_SMALL);
                    if ui
                        .add(
                            egui::Button::selectable(range.contains(&line), text)
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .min_size(egui::vec2(ui.available_width().min(200.), h)),
                        )
                        .clicked()
                    {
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
    if close {
        app.workspace.inspector = false;
    }
    if let Some(target) = focus {
        app.atlas.go(target);
    }
    if open {
        app.selection = Some(if matches!(n.kind, Kind::Symbol(_)) {
            Selection::Symbol(n.key.clone())
        } else {
            Selection::File(path.clone())
        });
        app.set_mode(Mode::Text);
    }
}
