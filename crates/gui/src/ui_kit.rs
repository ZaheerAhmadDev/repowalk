//! Shared view primitives for panels.
//! OWNER: integrator — pre-wired so parallel GUI cards never edit each other's
//! files (each card fills its own panel module; the chrome lives here).
use eframe::egui;

use crate::theme;

/// The hint a panel shows when the index is loaded but the analysis artifact is
/// not. One string for every caller, so the wording cannot drift — and so the
/// wording can be asserted without a UI (see the test below).
pub const NO_ANALYSIS_HINT: &str = "no analysis yet — re-open the repository to analyze it";

/// Centered empty-state card: what this view is, and why it has nothing to show.
///
/// Every panel renders this when it cannot show its data (no analysis yet, an
/// index-only open, a filter that matched nothing), so the app never shows a
/// blank pane. `hint` must name the thing that is actually missing ("no analysis
/// yet — re-open the repository"); it must **not** claim the view is unbuilt,
/// because every v2 view has shipped.
pub fn empty_state(ui: &mut egui::Ui, title: &str, hint: &str) {
    ui.add_space(theme::space_8());
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(theme::FONT_HEADING)
                .color(theme::text_secondary()),
        );
        if !hint.is_empty() {
            ui.add_space(theme::space_3());
            ui.label(
                egui::RichText::new(hint)
                    .size(theme::FONT_SMALL)
                    .color(theme::text_primary()),
            );
        }
    });
}

/// A horizontal strip of mutually exclusive view tabs.
///
/// Returns the tab that was clicked, if any. One widget for every mode and
/// panel, so switching views always feels the same.
pub fn tab_strip<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    current: T,
    tabs: &[(T, &str)],
) -> Option<T> {
    let mut picked = None;
    egui::Frame::new()
        .fill(theme::surface_e0())
        .stroke(egui::Stroke::new(1., theme::border_strong()))
        .corner_radius(theme::CORNER_MD)
        .inner_margin(theme::space_1())
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = theme::space_1();
                for (tab, label) in tabs {
                    if ui.selectable_label(*tab == current, *label).clicked() {
                        picked = Some(*tab);
                    }
                }
            });
        });
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression (PROD-7): an empty state may say what is missing, but it must
    /// never tell the reader the view itself is unbuilt — every v2 view shipped,
    /// and a scaffold line reads as "not done" to anyone who just opened a repo
    /// that only indexed.
    #[test]
    fn the_no_analysis_hint_never_claims_the_view_is_unbuilt() {
        let hint = NO_ANALYSIS_HINT.to_lowercase();
        assert!(!hint.contains("card"), "{hint}");
        assert!(!hint.contains("lands"), "{hint}");
        assert!(!hint.contains("not ready"), "{hint}");
        assert!(hint.contains("open"), "{hint}");
        assert!(hint.contains("repository"), "{hint}");
    }
}
