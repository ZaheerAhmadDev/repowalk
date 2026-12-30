use super::*;
use repowalk_core::model::SymbolKind;

impl Reader {
    pub(super) fn outline_ui(&mut self, ui: &mut Ui, d: &Document, src: &str, idx: &Index) {
        t::section_header(ui, "File outline");
        ui.weak(format!(
            "{} definitions · {} lines",
            self.outline.len(),
            d.starts.len()
        ));
        let recommended =
            self.outline
                .iter()
                .map(|&i| &idx.symbols[i])
                .find(|s| matches!(s.name.as_str(), "main" | "init" | "start"))
                .or_else(|| {
                    self.outline.iter().map(|&i| &idx.symbols[i]).find(|s| {
                        s.signature.starts_with("pub ") || s.signature.starts_with("export ")
                    })
                });
        if let Some(s) = recommended {
            if ui
                .button(format!("Start at {}", s.name))
                .on_hover_text("Possible entry by name or visible export. Check the callers.")
                .clicked()
            {
                self.line(d, src, s.start_line)
            }
        }
        // Proportional file strip. Combine dense runs into the same screen pixels.
        let (bar, r) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.), egui::Sense::click());
        let x = |i: usize| {
            bar.left() + bar.width() * (i.saturating_sub(1) as f32 / d.starts.len() as f32).min(1.)
        };
        let painter = ui.painter();
        painter.rect_filled(bar, 4., t::bg_base());
        let mut last = -2.;
        for &i in &self.outline {
            let s = &idx.symbols[i];
            let a = x(s.start_line);
            if a - last < 1. {
                continue;
            }
            last = a;
            let color = if matches!(s.kind, SymbolKind::Method | SymbolKind::Function) {
                t::info()
            } else {
                t::success()
            };
            let rect = egui::Rect::from_x_y_ranges(
                a..=(x(s.end_line + 1) - 1.).max(a + 1.),
                bar.top() + 5. ..=bar.bottom() - 5.,
            );
            painter.rect_filled(rect, 1., t::with_alpha(color, 130));
        }
        for l in [self.position.line, self.top_line] {
            let x = x(l);
            painter.vline(
                x,
                bar.y_range(),
                (
                    2.,
                    if l == self.position.line {
                        t::accent()
                    } else {
                        t::text_secondary()
                    },
                ),
            );
        }
        if let Some(p) = r.hover_pos() {
            let line = (((p.x - bar.left()) / bar.width()) * d.starts.len() as f32) as usize + 1;
            let hit = self
                .outline
                .iter()
                .map(|&i| &idx.symbols[i])
                .filter(|s| s.start_line <= line && s.end_line >= line)
                .min_by_key(|s| s.end_line - s.start_line);
            if r.clicked() {
                self.line(d, src, hit.map_or(line, |s| s.start_line));
            }
            r.on_hover_text(hit.map_or_else(|| format!("Line {line}"), |s| s.signature.clone()));
        }
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["All", "API", "Types", "Tests"].iter().enumerate() {
                ui.selectable_value(&mut self.filter, i, *label);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.outline_query)
                .hint_text("Filter definitions")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Fold routines").clicked() {
                self.position.folded = self
                    .outline
                    .iter()
                    .map(|&i| &idx.symbols[i])
                    .filter(|s| {
                        matches!(s.kind, SymbolKind::Function | SymbolKind::Method)
                            && s.end_line > s.start_line
                    })
                    .map(|s| s.start_line + 1..s.end_line + 1)
                    .collect();
                self.visible.clear();
            }
            if ui.button("Expand all").clicked() {
                self.position.folded.clear();
                self.visible.clear();
            }
        });
        let name = self.outline_query.to_lowercase();
        let rows: Vec<_> = self
            .outline
            .iter()
            .map(|&i| &idx.symbols[i])
            .filter(|s| match self.filter {
                1 => {
                    s.signature.starts_with("pub ")
                        || s.signature.starts_with("export ")
                        || d.path.ends_with(".py") && !s.name.starts_with('_')
                }
                2 => matches!(
                    s.kind,
                    SymbolKind::Class | SymbolKind::Enum | SymbolKind::Struct | SymbolKind::Trait
                ),
                3 => {
                    s.name.starts_with("test")
                        || s.name.ends_with("_test")
                        || repowalk_core::walk::test_path(&s.file)
                }
                _ => true,
            })
            .filter(|s| name.is_empty() || s.name.to_lowercase().contains(&name))
            .collect();
        if rows.is_empty() {
            ui.weak("No matching definitions.");
        }
        let mut target = None;
        ScrollArea::vertical()
            .id_salt("definition-rows")
            .max_height((ui.available_height() - 8.).max(170.))
            .show_rows(ui, t::row_height(), rows.len(), |ui, range| {
                for s in &rows[range] {
                    let active = (s.start_line..=s.end_line).contains(&self.position.line);
                    let label = format!("{}   {}–{}", s.name, s.start_line, s.end_line);
                    if ui
                        .add(
                            egui::Button::selectable(active, label)
                                .truncate()
                                .min_size(egui::vec2(ui.available_width(), t::row_height())),
                        )
                        .on_hover_text(&s.signature)
                        .clicked()
                    {
                        target = Some(s.start_line)
                    }
                }
            });
        if let Some(line) = target {
            self.line(d, src, line)
        }
    }
}
