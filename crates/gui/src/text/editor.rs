//! Editable syntax-highlighted pane: header bar (path · dirty · save),
//! egui_code_editor with line numbers, Ctrl+S, jump-to-line scroll. OWNER: RSK-18.
use eframe::egui;
use egui_code_editor::{CodeEditor, ColorTheme, Syntax};

use crate::app::App;
use crate::theme;

/// Line box used to turn a 1-based line number into a scroll offset.
const LINE_HEIGHT: f32 = theme::FONT_CODE * 1.55;
/// Approximate height of the single empty-state hint line.
const HINT_HEIGHT: f32 = 20.0;

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let Some(path) = app.open_file.clone() else {
        empty_state(ui);
        return;
    };
    let Some(saved) = app.editor_buffers.get(&path).cloned() else {
        empty_state(ui);
        return;
    };

    header(ui, app, &path, app.dirty_edits.contains(&path));

    let mut text = saved.clone();
    let lang = editor_language(&path);
    let jump = app.jump_line.take();

    let mut scroll = egui::ScrollArea::vertical()
        .id_salt(("editor", path.clone()))
        .auto_shrink([false, false]);
    if let Some(line) = jump {
        // The header is drawn outside this ScrollArea, so line 1 is the top of
        // the scroll content and the target is a direct line-height multiple.
        // Setting the offset (rather than scroll_to_rect) works on the first
        // frame after a jump, before the new file's content height is known —
        // which is why Health/Graph jumps used to land at line 1.
        let offset = (line.saturating_sub(1)) as f32 * LINE_HEIGHT;
        scroll = scroll.vertical_scroll_offset(offset);
    }
    let code_theme = code_theme();
    scroll.show(ui, |ui| {
        CodeEditor::default()
            .id_source(format!("editor-{path}"))
            .with_rows(24)
            .with_fontsize(theme::FONT_CODE)
            .with_theme(code_theme)
            .with_numlines(true)
            .with_wrap(false)
            // The app's outer ScrollArea is the only vertical scroller. The
            // CodeEditor's own vscroll nests a second viewport inside it, so
            // scrolling the outer area left the code put — another reason
            // jumps landed at line 1.
            .vscroll(false)
            .show(ui, &mut text, &lang);
    });

    // Store the edited buffer back; dirty iff it drifted from the saved copy.
    if text != saved {
        app.editor_buffers.insert(path.clone(), text);
        app.dirty_edits.insert(path);
        app.workspace.preview_reset();
    }
}

/// Header bar: path, unsaved marker, save action — then a hairline to the code.
fn header(ui: &mut egui::Ui, app: &mut App, path: &str, dirty: bool) {
    egui::Frame::new()
        .fill(theme::surface_e1())
        .inner_margin(egui::Margin::symmetric(
            theme::space_3() as i8,
            theme::space_2() as i8,
        ))
        .show(ui, |ui| {
            ui.set_min_height(theme::row_height());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(path)
                        .strong()
                        .color(theme::text_primary()),
                );
                if dirty {
                    ui.colored_label(theme::warning(), "●");
                    ui.label(
                        egui::RichText::new("unsaved")
                            .size(theme::FONT_SMALL)
                            .color(theme::warning()),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let save = egui::Button::new("Save (Ctrl+S)")
                        .min_size(egui::vec2(0.0, theme::row_height()));
                    if ui.add(save).clicked() {
                        app.save_open_file();
                    }
                });
            });
        });
    hairline(ui);
}

fn hairline(ui: &mut egui::Ui) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(0), theme::border_subtle());
}

fn empty_state(ui: &mut egui::Ui) {
    ui.centered_and_justified(|ui| {
        ui.add_space(((ui.available_height() - HINT_HEIGHT) * 0.5).max(theme::space_8()));
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Select a file from the tree, or press Ctrl+P")
                    .size(theme::FONT_BODY)
                    .color(theme::text_muted()),
            );
        });
    });
}

/// Shared lightweight lexical rules for the editor and virtual source rows.
pub(crate) fn editor_language(path: &str) -> Syntax {
    let c_like = |name| {
        Syntax::new(name)
            .with_case_sensitive(true)
            .with_comment("//")
            .with_comment_multiline(["/*", "*/"])
    };
    match path.rsplit('.').next().unwrap_or_default() {
        "py" | "pyi" => Syntax::python(),
        "rs" => Syntax::rust(),
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" => {
            c_like("JavaScript / TypeScript")
                .with_keywords([
                    "function",
                    "class",
                    "async",
                    "await",
                    "export",
                    "import",
                    "from",
                    "default",
                    "new",
                    "interface",
                    "extends",
                    "type",
                    "const",
                    "let",
                    "var",
                    "if",
                    "else",
                    "for",
                    "of",
                    "in",
                    "return",
                    "switch",
                    "case",
                    "break",
                    "continue",
                    "while",
                    "try",
                    "catch",
                    "throw",
                    "this",
                    "true",
                    "false",
                    "null",
                    "undefined",
                    "void",
                    "typeof",
                    "as",
                    "implements",
                ])
                .with_types(["boolean", "number", "string", "any", "never", "unknown"])
        }
        "go" => c_like("Go")
            .with_keywords([
                "func",
                "type",
                "struct",
                "package",
                "import",
                "var",
                "const",
                "if",
                "else",
                "for",
                "range",
                "return",
                "go",
                "defer",
                "interface",
                "map",
                "chan",
                "select",
                "switch",
                "case",
                "default",
                "break",
                "continue",
                "nil",
                "true",
                "false",
            ])
            .with_types(["bool", "int", "byte", "error", "string", "float64", "rune"]),
        "sh" | "bash" => Syntax::shell(),
        "sql" => Syntax::sql(),
        _ => Syntax::new("Plain text")
            .with_comment("\0")
            .with_comment_multiline(["\0", "\0"]),
    }
}

/// Syntax colours that match the active app theme. The editor used to hardcode
/// `AYU_DARK`, leaving a dark code pane inside the light shell.
pub(crate) fn code_theme() -> ColorTheme {
    match theme::active_mode() {
        theme::ThemeMode::Dark => ColorTheme::AYU_DARK,
        theme::ThemeMode::Light => ColorTheme::GITHUB_LIGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_theme_follows_the_active_mode() {
        theme::set_active(theme::ThemeMode::Light);
        assert_eq!(code_theme(), ColorTheme::GITHUB_LIGHT);
        theme::set_active(theme::ThemeMode::Dark);
        assert_eq!(code_theme(), ColorTheme::AYU_DARK);
    }
}
