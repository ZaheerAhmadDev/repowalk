//! File tree pane: directories grouped as collapsible nodes (tinted folder
//! glyphs), files carrying colored type chips, entrypoint markers ⟶, full-row
//! click targets → `Selection::File`. OWNER: RSK-17.
use eframe::egui;
use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use crate::app::{App, Selection};
use crate::theme;
use repowalk_core::model::{FileEntry, Index};

use super::FilesDock;

/// One indexed file, already split for rendering.
struct FileRow {
    name: String,
    path: String,
    entrypoint: bool,
    lines: usize,
}

/// Directory node: files at this level plus nested subdirectories (sorted).
struct DirNode {
    full: String,
    files: Vec<FileRow>,
    subdirs: BTreeMap<String, DirNode>,
}

impl DirNode {
    fn new(full: &str) -> Self {
        Self {
            full: full.to_string(),
            files: Vec::new(),
            subdirs: BTreeMap::new(),
        }
    }

    /// Last path component — nesting is already expressed by indentation.
    fn name(&self) -> &str {
        match self.full.rsplit_once('/') {
            Some((_, last)) => last,
            None => &self.full,
        }
    }
}

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        return;
    };

    files_header(ui, app);

    let root = cached_tree(ui.ctx(), &idx);

    egui::ScrollArea::vertical()
        .id_salt("file-tree")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            file_rows(ui, app, &root.files);
            for dir in root.subdirs.values() {
                dir_ui(ui, app, dir, 0);
            }
        });
}

/// The FILES heading, and the view's drag story:
/// * **docked** — the label is a grab handle: dragging it beyond the click
///   threshold pops the tree out as a floating panel at the cursor;
/// * **floating** — the title bar already drags the window natively, so this
///   row carries the re-dock buttons instead.
///
/// The tree keeps its collapse memory through all of it (egui memory keyed on
/// the dir paths, not the container).
fn files_header(ui: &mut egui::Ui, app: &mut App) {
    ui.add_space(theme::space_1());
    ui.horizontal(|ui| {
        let docked = app.files_dock != FilesDock::Float;
        if docked {
            let resp = ui.add(
                egui::Label::new(
                    egui::RichText::new("FILES")
                        .size(theme::FONT_SMALL)
                        .strong()
                        .color(theme::text_muted()),
                )
                .sense(egui::Sense::click_and_drag()),
            );
            let resp =
                resp.on_hover_text("drag to pull the file tree out — it floats, then re-docks");
            let pulled = resp.dragged_by(egui::PointerButton::Primary)
                && crate::diagrams::interact::beyond_tolerance(
                    resp.total_drag_delta().unwrap_or(egui::Vec2::ZERO),
                    crate::diagrams::interact::CLICK_TOLERANCE,
                );
            if pulled {
                app.files_dock = FilesDock::Float;
                app.files_float_pos = ui
                    .input(|i| i.pointer.hover_pos())
                    .map(|p| p - egui::vec2(60.0, 8.0));
            }
        } else {
            ui.label(
                egui::RichText::new("FILES")
                    .size(theme::FONT_SMALL)
                    .strong()
                    .color(theme::text_muted()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("dock right")
                    .on_hover_text("put the tree into the right side panel")
                    .clicked()
                {
                    app.files_dock = FilesDock::Right;
                    app.files_float_pos = None;
                }
                if ui
                    .button("dock left")
                    .on_hover_text("put the tree back into the left side panel")
                    .clicked()
                {
                    app.files_dock = FilesDock::Left;
                    app.files_float_pos = None;
                }
            });
        }
    });
    ui.add_space(theme::space_1());
}

// One tree per immutable index. A weak reference prevents address reuse
// without keeping the previous repository's full index alive.
fn cached_tree(ctx: &egui::Context, index: &Arc<Index>) -> Arc<DirNode> {
    type Cached = (Weak<Index>, Arc<DirNode>);
    let id = egui::Id::unique("text-files-tree");
    let key = Arc::downgrade(index);
    if let Some((saved, tree)) = ctx.data_mut(|d| d.get_temp::<Cached>(id)) {
        if key.ptr_eq(&saved) {
            return tree;
        }
    }
    let tree = Arc::new(build_tree(&index.files));
    ctx.data_mut(|d| d.insert_temp(id, (key, tree.clone())));
    tree
}

/// Group repo-relative paths into a directory tree (deterministic: `BTreeMap`).
fn build_tree(files: &[FileEntry]) -> DirNode {
    let mut root = DirNode::new("");
    for f in files {
        let (dir, name) = match f.path.rsplit_once('/') {
            Some((d, n)) => (d, n),
            None => ("", f.path.as_str()),
        };

        let mut node = &mut root;
        let mut prefix = String::new();
        for comp in dir.split('/').filter(|c| !c.is_empty()) {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(comp);
            let full = prefix.clone();
            node = node
                .subdirs
                .entry(comp.to_string())
                .or_insert_with(|| DirNode::new(&full));
        }

        node.files.push(FileRow {
            name: name.to_string(),
            path: f.path.clone(),
            entrypoint: f.is_entrypoint,
            lines: f.lines,
        });
    }
    root.files.sort_by(|a, b| a.name.cmp(&b.name));
    root
}

fn dir_ui(ui: &mut egui::Ui, app: &mut App, dir: &DirNode, depth: usize) {
    // Top level stays open so the first click isn't a hunt; deeper nodes remember
    // their own state and open when they contain the active file.
    let default_open = depth == 0 || contains_open(app, dir);

    let state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        egui::Id::unique(("text-tree-dir", dir.full.clone())),
        default_open,
    );
    // Folders are shapes, files are type chips: the open/closed glyph tells you
    // what a row *is* before you read its name.
    let open = state.is_open();
    state
        .show_header(ui, |ui| {
            ui.label(
                crate::icons::glyph(
                    if open {
                        crate::icons::FOLDER_OPENED
                    } else {
                        crate::icons::FOLDER
                    },
                    14.0,
                )
                .color(theme::module_color(&dir.full)),
            );
            ui.label(
                egui::RichText::new(dir.name())
                    .strong()
                    .color(theme::text_primary()),
            );
        })
        .body(|ui| {
            file_rows(ui, app, &dir.files);
            for sub in dir.subdirs.values() {
                dir_ui(ui, app, sub, depth + 1);
            }
        });
}

fn contains_open(app: &App, dir: &DirNode) -> bool {
    app.open_file
        .as_deref()
        .is_some_and(|open| open.starts_with(&format!("{}/", dir.full)))
}

// Directory bodies have variable heights. Window each fixed-height run
// separately so folder expansion and the outer scroll area keep their geometry.
fn visible_rows(top: f32, bottom: f32, stride: f32, len: usize) -> std::ops::Range<usize> {
    let first = ((top / stride).floor() as usize).saturating_sub(1).min(len);
    let end = ((bottom / stride).ceil() as usize)
        .saturating_add(1)
        .min(len);
    first..end.max(first)
}

fn file_rows(ui: &mut egui::Ui, app: &mut App, rows: &[FileRow]) {
    let stride = theme::row_height() + ui.spacing().item_spacing.y;
    let y = ui.cursor().top();
    let clip = ui.clip_rect();
    let range = visible_rows(clip.top() - y, clip.bottom() - y, stride, rows.len());
    let skip = |ui: &mut egui::Ui, n: usize| {
        if n != 0 {
            ui.add_space(n as f32 * stride);
            // list_row allocates one click target and one contents scope.
            ui.skip_ahead_auto_ids(n * 2);
        }
    };
    skip(ui, range.start);
    for row in &rows[range.clone()] {
        file_row(ui, app, row);
    }
    skip(ui, rows.len() - range.end);
}

/// Full-row file target: entrypoint marker, type chip, name, right-aligned
/// line count.
fn file_row(ui: &mut egui::Ui, app: &mut App, row: &FileRow) {
    let selected = app.open_file.as_deref() == Some(row.path.as_str());
    let path = row.path.clone();

    let mut name_clicked = false;
    let resp = theme::list_row(ui, selected, ("text-tree-file", path.clone()), |ui| {
        // Transparent marker keeps names aligned; entrypoints read in accent.
        let marker = if row.entrypoint {
            theme::accent()
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.colored_label(marker, ">");
        crate::icons::file_mark(ui, &row.path, 14.0);
        name_clicked = ui
            .add(
                egui::Label::new(egui::RichText::new(&row.name).color(if selected {
                    theme::text_primary()
                } else {
                    theme::text_secondary()
                }))
                .truncate()
                .selectable(false)
                .sense(egui::Sense::click()),
            )
            .on_hover_text(&row.path)
            .clicked();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.colored_label(
                theme::text_muted(),
                egui::RichText::new(row.lines.to_string()).size(theme::FONT_SMALL),
            );
        });
    });

    if resp.clicked() || name_clicked {
        app.select(Selection::File(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees_expire_on_project_change_without_retaining_the_index() {
        let ctx = egui::Context::default();
        let old = Arc::new(Index::new("."));
        let first = cached_tree(&ctx, &old);
        assert!(Arc::ptr_eq(&first, &cached_tree(&ctx, &old)));
        let weak = Arc::downgrade(&old);
        drop(old);
        assert!(weak.upgrade().is_none());
        let second = cached_tree(&ctx, &Arc::new(Index::new(".")));
        assert!(!Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn scrolling_the_tree_can_open_the_last_file() {
        use egui_kittest::{kittest::Queryable, Harness};
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000., 650.))
            .allow_missing_glyphs()
            .build_eframe(|cc| App::new(cc));
        let mut idx = Index::new(".");
        let app = h.state_mut();
        for i in 0..250 {
            let path = format!("file_{i:03}.py");
            app.editor_buffers.insert(path.clone(), "x = 1".into());
            idx.files.push(FileEntry {
                path,
                lang: "python".into(),
                lines: 1,
                mtime: 0,
                is_entrypoint: false,
            });
        }
        app.index = Some(Arc::new(idx));
        app.show_sidebar = false;
        app.select(Selection::File("file_001.py".into()));
        h.run_steps(4);
        assert!(h.query_by_label("file_249.py").is_none());
        h.get_by_label("file_000.py").hover();
        h.step();
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -20000.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(32);
        assert!(h.query_by_label("file_000.py").is_none());
        let rect = h.get_by_label("file_249.py").rect();
        assert!(rect.center().y < 650., "{rect:?}");
        h.get_by_label("file_249.py").hover();
        h.step();
        h.get_by_label("file_249.py").click();
        h.run_steps(3);
        assert_eq!(
            h.state().open_file.as_deref(),
            Some("file_249.py"),
            "{rect:?}"
        );
    }

    #[test]
    fn scroll_windows_include_first_middle_and_final_rows() {
        assert_eq!(visible_rows(-30., 60., 30., 5000), 0..3);
        assert_eq!(visible_rows(3000., 3060., 30., 5000), 99..103);
        assert_eq!(visible_rows(149940., 150000., 30., 5000), 4997..5000);
        assert_eq!(visible_rows(151000., 152000., 30., 5000), 5000..5000);
        assert_eq!(visible_rows(-60., -40., 30., 0), 0..0);
    }
}
