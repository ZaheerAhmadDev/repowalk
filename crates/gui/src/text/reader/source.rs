use super::*;
use egui::text::CCursor;

impl Reader {
    pub(super) fn selected(&self) -> Range<usize> {
        self.report
            .levels
            .get(self.position.level)
            .or(self.report.levels.first())
            .cloned()
            .unwrap_or_default()
    }
    pub(super) fn source(&mut self, ui: &mut Ui, d: &Document, src: &str) {
        if let Some(p) = self.position.pin.clone() {
            ui.horizontal(|ui| {
                ui.strong("Pinned");
                ui.label(&p.0);
                if ui.small_button("Unpin").clicked() {
                    self.position.pin = None;
                }
            });
            ScrollArea::both()
                .id_salt("pinned-range")
                .max_height(94.)
                .show(ui, |ui| {
                    ui.monospace(&p.1);
                });
        }
        if let Some((name, body)) = &self.peek {
            ui.colored_label(t::accent(), name);
            ScrollArea::both()
                .id_salt("definition-peek")
                .max_height(120.)
                .show(ui, |ui| {
                    ui.monospace(body);
                });
        }
        if !ui.ctx().egui_wants_keyboard_input() {
            let delta = ui.input(|i| {
                if i.modifiers.is_none() {
                    i32::from(i.key_pressed(egui::Key::ArrowDown))
                        - i32::from(i.key_pressed(egui::Key::ArrowUp))
                } else {
                    0
                }
            });
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp)) {
                self.position.level =
                    (self.position.level + 1).min(self.report.levels.len().saturating_sub(1));
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown)) {
                self.position.level = self.position.level.saturating_sub(1);
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::C)) {
                ui.ctx().copy_text(src[self.selected()].to_owned());
            }
            if delta != 0 {
                self.line(
                    d,
                    src,
                    self.position.line.saturating_add_signed(delta as isize),
                )
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.clear_slice();
                self.peek = None;
                self.position.level = 0;
            }
        }
        self.prepare(d, src);
        if self.slice.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("Local slice · {} lines", self.visible.len()));
                if ui.button("Show full source").clicked() {
                    self.clear_slice();
                }
                ui.weak("Esc or select a line to leave the slice");
            });
        }
        self.prepare_rows(d);
        let height = t::row_height().max(22.);
        let mut scroll = ScrollArea::both()
            .id_salt(("deep-code", &d.path))
            .auto_shrink([false, false]);
        if self.restore {
            scroll = scroll.scroll_offset(self.position.scroll);
            self.restore = false;
        } else if self.reveal {
            let pos = self.visible.partition_point(|&n| n < self.position.line);
            scroll = scroll.vertical_scroll_offset((pos.saturating_sub(5) as f32) * height);
        }
        self.reveal = false;
        let selected = self.selected();
        let syntax = super::super::editor::editor_language(&d.path);
        let editor = egui_code_editor::CodeEditor::default()
            .with_fontsize(t::FONT_CODE)
            .with_theme(super::super::editor::code_theme())
            .with_numlines(false);
        let mut clicked = None;
        let mut drag_target = None;
        let pointer = ui.input(|i| i.pointer.latest_pos());
        ui.spacing_mut().item_spacing.y = 0.;
        let out = scroll.show_rows(ui, height, self.visible.len(), |ui, rows| {
            let w = ui.clip_rect().width();
            for i in rows {
                let line = self.visible[i];
                let range = d.row(src, line);
                let input = &src[range.clone()];
                let text = &input[..input.floor_char_boundary(8192)];
                let active = line == self.position.line;
                let guard = self
                    .slice
                    .as_ref()
                    .is_some_and(|s| s.evidence.guards.contains(&line))
                    || self
                        .report
                        .guards
                        .iter()
                        .any(|s| d.line(s.range.start) == line);
                let usage = self.position.pane == Pane::Values
                    && self
                        .report
                        .uses
                        .iter()
                        .any(|s| d.line(s.range.start) == line);
                let marked = range.end > selected.start && range.start < selected.end;
                let (job, _, _) =
                    egui_code_editor::highlighting::highlight(ui.ctx(), &editor, text, &syntax);
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                let (rect, res) = ui.allocate_exact_size(
                    egui::vec2(w.max(galley.size().x + 95.), height),
                    egui::Sense::click_and_drag(),
                );
                let pos = rect.left_center() + egui::vec2(72., -galley.size().y / 2.);
                let accent = if active {
                    t::accent()
                } else if guard {
                    t::success()
                } else {
                    t::info()
                };
                let painter = ui.painter();
                if active || guard || usage || marked || res.hovered() {
                    painter.rect_filled(
                        rect,
                        0.,
                        if res.hovered() && !active {
                            t::surface_hover()
                        } else {
                            t::with_alpha(accent, if active { 38 } else { 18 })
                        },
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_size(rect.min, egui::vec2(3., height)),
                        0.,
                        accent,
                    );
                }
                painter.text(
                    rect.left_center() + egui::vec2(55., 0.),
                    egui::Align2::RIGHT_CENTER,
                    format!(
                        "{}{}",
                        if guard {
                            "? "
                        } else if usage {
                            "· "
                        } else {
                            ""
                        },
                        line
                    ),
                    egui::FontId::monospace(t::FONT_SMALL),
                    if active || guard || usage {
                        accent
                    } else {
                        t::text_muted()
                    },
                );
                if marked {
                    let x = |b: usize| {
                        let offset = b.saturating_sub(range.start).min(text.len());
                        pos.x
                            + galley
                                .pos_from_cursor(CCursor::new(
                                    text[..text.floor_char_boundary(offset)].chars().count(),
                                ))
                                .left()
                    };
                    painter.rect_filled(
                        egui::Rect::from_x_y_ranges(
                            x(selected.start)..=x(selected.end),
                            rect.y_range(),
                        ),
                        2.,
                        t::accent_subtle(65),
                    );
                }
                let byte_at = |p: egui::Pos2| {
                    if p.x < pos.x {
                        range.start + input.len() - input.trim_start().len()
                    } else {
                        d.byte(src, line, galley.cursor_from_pos(p - pos).index.into())
                    }
                };
                if res.clicked() {
                    clicked = res.interact_pointer_pos().map(byte_at);
                }
                if self.slice.is_none() && res.drag_started() {
                    self.drag_start = ui.input(|i| i.pointer.press_origin()).map(byte_at);
                }
                if let Some(p) = pointer.filter(|&p| rect.contains(p) && ui.clip_rect().contains(p))
                {
                    drag_target = Some(byte_at(p));
                }
                if let Some(fold) = self
                    .position
                    .folded
                    .iter()
                    .find(|r| self.slice.is_none() && r.start == line + 1)
                {
                    painter.text(
                        egui::pos2(pos.x + galley.size().x + 14., rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("… L{}–{}", fold.start, fold.end - 1),
                        egui::FontId::monospace(t::FONT_SMALL),
                        t::accent(),
                    );
                }
                if input.len() > text.len() {
                    res.on_hover_text("Long line clipped at 8 KiB. Edit shows the full buffer.");
                }
                painter.galley(pos, galley, t::text_primary());
                if self.position.pane == Pane::Paths && !active && self.scenario.excluded(d, line) {
                    painter.rect_filled(rect, 0., t::with_alpha(t::bg_base(), 155));
                }
            }
        });
        self.position.scroll = out.state.clamped_offset();
        self.top_line = self
            .visible
            .get((self.position.scroll.y / height) as usize)
            .copied()
            .unwrap_or(1);
        if let (Some(from), Some(to)) = (self.drag_start, drag_target) {
            if from != to && from <= src.len() {
                let range = from.min(to)..from.max(to);
                self.select(d, range.start, false);
                self.position.anchor = Some(d.anchor(range));
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.drag_start = None;
        }
        if let Some(at) = clicked {
            let sliced = self.slice.is_some();
            self.clear_slice();
            self.select(d, at, sliced);
            if self.position.pane == Pane::Outline {
                self.position.pane = Pane::Line
            }
        }
    }
}
