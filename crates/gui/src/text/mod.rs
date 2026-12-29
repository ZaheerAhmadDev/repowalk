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

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    // FILES tree: docked side panel or floating window, per the drag handle.
    // Explorer already shows the file tree. Keep floating tools in place.
    let duplicate = app.show_sidebar
        && (app.sidebar_tab == crate::sidebar::Tab::Explorer || ui.available_width() < 620.);
    match app.files_dock {
        FilesDock::Float => {
            let mut float = egui::Window::new("FILES")
                .id(egui::Id::new("text-files-float"))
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
        _ if duplicate => {}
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

/// First run uses the same folder picker and index worker as the toolbar.
pub(crate) fn open_repository(ui: &mut egui::Ui, app: &mut App) {
    let width = (ui.available_width() - theme::space_6()).clamp(240., 520.);
    let top = ((ui.available_height() - 380.) * 0.40).max(0.);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(top);
        ui.vertical_centered(|ui| {
            ui.set_max_width(width);
            crate::atlas::motif(ui);
            ui.add_space(theme::space_3());
            ui.label(
                egui::RichText::new("Open a repository")
                    .strong()
                    .size(theme::WELCOME_TITLE),
            );
            ui.label(
                egui::RichText::new("Explore dependencies, follow calls and jump to source.")
                    .color(theme::text_secondary()),
            );
            ui.add_space(theme::space_4());
            egui::Frame::new()
                .fill(theme::surface_e0())
                .corner_radius(12)
                .inner_margin(20)
                .stroke((1., theme::border_strong()))
                .show(ui, |ui| {
                    ui.set_width(width - 42.);
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut app.repo_input)
                            .hint_text("Local folder path")
                            .desired_width(f32::INFINITY)
                            .margin(10.),
                    );
                    let submit =
                        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui
                        .add_sized(
                            [ui.available_width(), theme::TOOLBAR_HEIGHT],
                            egui::Button::new("Open Git worktree"),
                        )
                        .on_hover_text("Choose any folder inside a checkout to open its Git root")
                        .clicked()
                    {
                        app.browse_git_tree();
                    }
                    ui.columns(2, |cols| {
                        if cols[0]
                            .add_sized(
                                [cols[0].available_width(), 36.],
                                egui::Button::new("Open folder"),
                            )
                            .clicked()
                        {
                            app.browse_folder();
                        }
                        if cols[1]
                            .add_sized(
                                [cols[1].available_width(), 36.],
                                egui::Button::new(
                                    egui::RichText::new("Open repository")
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(theme::accent_pressed()),
                            )
                            .clicked()
                            || submit
                        {
                            if app.repo_input.trim().is_empty() {
                                app.browse_folder();
                            } else {
                                app.start_indexing(PathBuf::from(app.repo_input.trim()));
                            }
                        }
                    });
                });
            ui.add_space(theme::space_2());
            ui.weak("Local analysis   ·   Rust, Python, TypeScript, JavaScript and Go");
            if !app.recent_repos.is_empty() {
                ui.add_space(theme::space_4());
                ui.strong("Recent repositories");
                for path in app.recent_repos.clone() {
                    if ui.link(&path).clicked() {
                        app.repo_input = path.clone();
                        app.start_indexing(PathBuf::from(path));
                    }
                }
            }
        });
    });
}

/// Bottom explain strip: `CollapsingHeader`-style panel that opens on its own when
/// a symbol is selected and stays put once the user drags it shut.
fn explain_strip(ui: &mut egui::Ui, app: &mut App) {
    let ctx = ui.ctx().clone();
    let open_id = egui::Id::new("text-explain-open");
    let closed_for_id = egui::Id::new("text-explain-closed-for");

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
