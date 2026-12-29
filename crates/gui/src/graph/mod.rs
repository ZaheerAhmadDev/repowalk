//! Graph mode: egui_graphs adapter + legend + interaction. OWNER of aggregate: main; parts: RSK-19/20.
mod connections;
pub mod filter;
pub mod interaction;
pub mod render;

use crate::app::App;
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    // Fixed strips first (legend, then trace/hover chrome), then the
    // BG_BASE canvas frame — chrome never scrolls with the graph.
    render::legend(ui, app);
    breadcrumbs(ui, app);
    interaction::handle(ui, app);
    render::ui(ui, app);
}

fn breadcrumbs(ui: &mut egui::Ui, app: &App) {
    let mut state = render::load_state(ui.ctx());
    if state.directory.is_empty() {
        return;
    }
    if let (Some(index), Some(previous)) = (&app.index, &state.last_sig) {
        if index.repo_root != previous.repo {
            state.directory.clear();
            render::save_state(ui.ctx(), state);
            return;
        }
    }
    let folder = state.directory.clone();
    ui.horizontal_wrapped(|ui| {
        if ui.link("Repository").clicked() {
            state.directory.clear();
        }
        let mut end = 0;
        for component in folder.split('/') {
            end += component.len();
            let path = &folder[..end];
            ui.label("›");
            if path == folder {
                ui.label(component).on_hover_text(path);
            } else if ui
                .push_id(path, |ui| ui.link(component).on_hover_text(path))
                .inner
                .clicked()
            {
                state.directory = path.into();
            }
            end += 1;
        }
    });
    render::save_state(ui.ctx(), state);
}
