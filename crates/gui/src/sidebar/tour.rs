//! One reading order for Atlas and the source sidebar. Each host decides how
//! to open a stop. Rendering and navigation only touch the visible rows.
use crate::app::{App, Selection};
use crate::atlas::Catalog;
use crate::sidebar::data_row;
use crate::theme;
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    if app.index.is_none() {
        return;
    }
    let catalog = app.atlas.catalog.clone();
    theme::section_header(ui, "Tour — start here");
    if let Some(path) = steps(ui, &catalog, app.open_file.as_deref(), 320.) {
        app.select(Selection::File(path.to_owned()));
    }
}

pub(crate) fn steps<'a>(
    ui: &mut egui::Ui,
    catalog: &'a Catalog,
    path: Option<&str>,
    max_height: f32,
) -> Option<&'a str> {
    let items = &catalog.tour;
    let total = items.len();
    if total == 0 {
        ui.weak("No files to tour.");
        return None;
    }
    let current = path.and_then(|p| catalog.tour_position(p));
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(i) = current {
            ui.strong(format!("{} of {total}", i + 1));
            if ui
                .add_enabled(i > 0, egui::Button::new("Previous"))
                .clicked()
            {
                chosen = i.checked_sub(1);
            }
            if ui
                .add_enabled(i + 1 < total, egui::Button::new("Next"))
                .clicked()
            {
                chosen = Some(i + 1);
            }
        } else {
            if ui.button("Start tour").clicked() {
                chosen = Some(0);
            }
            ui.weak(format!("{total} stops"));
        }
    });

    if let Some(i) = current {
        egui::ScrollArea::vertical()
            .id_salt(("tour-reason", i))
            .max_height(theme::row_height() * 2.5)
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(&items[i].why)
                        .small()
                        .color(theme::text_secondary()),
                );
            });
    }
    let row = theme::row_height();
    let height = max_height.min(ui.available_height()).max(row);
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("tour-steps")
        .max_height(height);
    // Recenter only when the selected file changes. Manual scrolling stays free.
    let key = ui.id().with("tour-focus");
    let previous = ui.data_mut(|data| {
        let old = data.get_temp::<Option<usize>>(key);
        data.insert_temp(key, current);
        old
    });
    if previous != Some(current) {
        let pitch = row + ui.spacing().item_spacing.y;
        let y = current.unwrap_or_default() as f32 * pitch;
        scroll = scroll.vertical_scroll_offset((y - (height - row) / 2.).max(0.));
    }
    scroll.show_rows(ui, row, total, |ui, range| {
        for i in range {
            let item = &items[i];
            let name = format!("{}. {}", i + 1, item.path);
            let response = data_row(ui, Some(i) == current, ("tour", i), &name, None);
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            if response.on_hover_text(&item.why).clicked() {
                chosen = Some(i);
            }
        }
    });
    chosen.map(|i| items[i].path.as_str())
}
