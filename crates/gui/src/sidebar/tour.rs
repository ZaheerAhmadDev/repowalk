//! Guided tour panel (reading order, clickable into text mode). OWNER: RSK-16.
use eframe::egui;

use crate::app::{App, Selection};
use crate::sidebar::data_row;
use crate::theme;
pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    if app.index.is_none() {
        return;
    };
    let catalog = app.atlas.catalog.clone();
    let items = &catalog.tour;

    theme::section_header(ui, "Tour — start here");
    if items.is_empty() {
        ui.label(
            egui::RichText::new("nothing to tour")
                .size(theme::FONT_SMALL)
                .color(theme::text_muted()),
        );
        return;
    }

    let cap = ui
        .available_height()
        .clamp(theme::row_height() * 3.0, 320.0);
    egui::ScrollArea::vertical()
        .id_salt("sidebar-tour")
        .max_height(cap)
        .show(ui, |ui| {
            for (i, item) in items.iter().take(20).enumerate() {
                let selected = app.open_file.as_deref() == Some(item.path.as_str());
                let name = format!("{}. {}", i + 1, item.path);
                let resp = data_row(ui, selected, ("tour-item", i), name, None);
                if resp.clicked() {
                    let path = item.path.clone();
                    app.select(Selection::File(path));
                }
                // "Why this file" line, muted small so it reads as secondary text.
                ui.horizontal(|ui| {
                    ui.add_space(theme::space_2());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&item.why)
                                .size(theme::FONT_SMALL)
                                .color(theme::text_muted()),
                        )
                        .truncate(),
                    );
                });
            }
        });
}
