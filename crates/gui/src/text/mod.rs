//! Text mode: file tree (left) + editable pane (rest) + explain strip (bottom).
//! OWNER of aggregate: main agent; parts: RSK-17/18.
use eframe::egui;
use std::path::PathBuf;

use crate::app::{App, Selection};
use crate::theme;

pub mod editor;
pub mod tree;

/// Where the Text-mode FILES tree sits. The default is docked left like the
/// original layout; the header is the grab handle that pulls it out to a
/// floating panel (VS Code-style view dragging), and buttons in the floating
/// header re-dock either side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilesDock {
    #[default]
    Left,
    Right,
    Float,
}

/// Empty-state card metrics — the content is fixed, so a pre-measured height is
/// enough to center it without a second layout pass.
const CARD_WIDTH: f32 = 440.0;
const CARD_HEIGHT: f32 = 152.0;

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    if app.index.is_none() {
        open_repository(ui, app);
        return;
    }

    // FILES tree: docked side panel or floating window, per the drag handle.
    match app.files_dock {
        FilesDock::Float => {
            let mut float = egui::Window::new("FILES")
                .id(egui::Id::unique("text-files-float"))
                .resizable(true)
                .collapsible(false)
                .default_width(280.0)
                .default_height(420.0)
                .max_width(440.0)
                .min_width(200.0)
                .frame(
                    eframe::egui::Frame::new()
                        .fill(theme::surface_e2())
                        .stroke(egui::Stroke::new(1.0, theme::border_subtle()))
                        .corner_radius(egui::CornerRadius::same(theme::CORNER_MD))
                        .inner_margin(egui::Margin::symmetric(
                            theme::space_3() as i8,
                            theme::space_3() as i8,
                        )),
                );
            if let Some(pos) = app.files_float_pos {
                // Consume the undock position once: after this frame the egui
                // window owns its position in memory and native title-drag
                // moves it freely.
                float = float.current_pos(pos);
                app.files_float_pos = None;
            }
            float.show(ui, |ui| {
                tree::ui(ui, app);
            });
        }
        dock => {
            let panel = match dock {
                FilesDock::Left => eframe::egui::Panel::left("text-files"),
                FilesDock::Right => eframe::egui::Panel::right("text-files-r"),
                FilesDock::Float => unreachable!("handled above"),
            };
            // Same dynamic cap as the main sidebar: a narrow screen keeps the
            // majority of the window for the document itself.
            let max_files = (ui.ctx().viewport_rect().width() * 0.45)
                .clamp(theme::SIDEBAR_MIN, theme::SIDEBAR_MAX);
            panel
                .resizable(true)
                .default_size(240.0)
                .min_size(180.0)
                .max_size(max_files)
                .show(ui, |ui| {
                    eframe::egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(
                            theme::space_3() as i8,
                            theme::space_3() as i8,
                        ))
                        .show(ui, |ui| tree::ui(ui, app));
                });
        }
    }

    // Bottom: explain strip. Auto-expands when a symbol lands, collapses on demand.
    explain_strip(ui, app);

    // Rest: editor.
    editor::ui(ui, app);
}

/// Centered "open a repository" card — the only place a repo path can be typed
/// before an index exists (once indexed, Open lives in the toolbar).
fn open_repository(ui: &mut egui::Ui, app: &mut App) {
    ui.centered_and_justified(|ui| {
        // Dynamic: the card never claims more than ~90% of a small window.
        let card_w = CARD_WIDTH.min((ui.available_width() * 0.9).max(320.0));
        ui.add_space(((ui.available_height() - CARD_HEIGHT) * 0.5).max(theme::space_6()));
        ui.vertical_centered(|ui| {
            ui.allocate_ui(egui::vec2(card_w, 0.0), |ui| {
                egui::Frame::new()
                    .fill(theme::surface_e2())
                    .stroke(egui::Stroke::new(1.0, theme::border_subtle()))
                    .corner_radius(egui::CornerRadius::same(theme::CORNER_MD))
                    .inner_margin(egui::Margin::symmetric(
                        theme::space_6() as i8,
                        theme::space_6() as i8,
                    ))
                    .show(ui, |ui| {
                        ui.set_min_width(card_w * 0.7 - 2.0 * theme::space_6());
                        ui.label(
                            egui::RichText::new("Open a repository")
                                .size(theme::FONT_HEADING)
                                .strong()
                                .color(theme::text_primary()),
                        );
                        ui.add_space(theme::space_2());
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    "Point repowalk at a local checkout — it will index files, \
                                     symbols, and call edges.",
                                )
                                .size(theme::FONT_SMALL)
                                .color(theme::text_muted()),
                            )
                            .wrap(),
                        );
                        ui.add_space(theme::space_4());
                        // Wrapped row: at the minimum window size the card is
                        // narrow, and a fixed 300px field + button used to
                        // overflow the right edge. The field shrinks to leave
                        // room for the button; the button wraps if it must.
                        ui.horizontal_wrapped(|ui| {
                            let input_w = (ui.available_width() - 128.0).max(120.0);
                            let resp = egui::TextEdit::singleline(&mut app.repo_input)
                                .hint_text("/path/to/repo")
                                .desired_width(input_w)
                                .show(ui);
                            let submitted = resp.response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let ready = !app.repo_input.trim().is_empty();
                            if ui
                                .add_enabled(ready, egui::Button::new("Open repository"))
                                .clicked()
                                || (submitted && ready)
                            {
                                let path = PathBuf::from(app.repo_input.trim());
                                app.start_indexing(path);
                            }
                        });
                        ui.add_space(theme::space_1());
                        // No path typing required: one click, pick a folder
                        // in the OS dialog, the index builds itself.
                        if ui
                            .button("Browse… — pick a folder")
                            .on_hover_text("open the OS directory picker instead of typing a path")
                            .clicked()
                        {
                            app.browse_folder();
                        }
                    });
            });
        });
    });
}

/// Bottom explain strip: `CollapsingHeader`-style panel that opens on its own when
/// a symbol is selected and stays put once the user drags it shut.
fn explain_strip(ui: &mut egui::Ui, app: &mut App) {
    let ctx = ui.ctx().clone();
    let open_id = egui::Id::unique("text-explain-open");
    let closed_for_id = egui::Id::unique("text-explain-closed-for");

    // Default open so the "select a symbol" hint is discoverable on first run.
    let mut open = ctx
        .data_mut(|d| d.get_temp::<bool>(open_id))
        .unwrap_or(true);
    let closed_for: Option<String> = ctx
        .data_mut(|d| d.get_temp::<Option<String>>(closed_for_id))
        .flatten();

    let symbol: Option<String> = match &app.selection {
        Some(Selection::Symbol(id)) => Some(id.clone()),
        _ => None,
    };
    if let Some(id) = &symbol {
        if closed_for.as_deref() != Some(id.as_str()) {
            open = true;
        }
    }

    egui::Panel::bottom("text-explain")
        .resizable(true)
        .default_size(160.0)
        .min_size(88.0)
        .max_size(200.0)
        .show_collapsible(ui, &mut open, |ui| crate::explain::card(ui, app));

    let closed_for = if open { None } else { symbol };
    ctx.data_mut(|d| {
        d.insert_temp(open_id, open);
        d.insert_temp(closed_for_id, closed_for);
    });
}
