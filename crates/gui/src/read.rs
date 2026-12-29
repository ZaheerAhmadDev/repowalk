//! U2: the "Explain this file" reading view. One page answers what a file is,
//! what it does, who uses it, and how its logic flows — stitched entirely from
//! the adopted index, the v2 analysis, cached metrics and the existing Explain
//! card. No new analysis passes run here.
//!
//! Cross-links drive the shared [`Selection`](crate::app::Selection): symbol
//! rows and caller/callee links use `select_in_view` so the reader stays on the
//! page, while the footer jumps to the source/diagrams/flow views that already
//! exist.
use eframe::egui;
use std::collections::HashSet;
use std::sync::Arc;

use crate::app::{App, Mode, Selection};
use crate::diagrams::DiagramsTab;
use crate::explain;
use crate::theme;
use repowalk_core::analysis::Analysis;
use repowalk_core::model::{Index, Symbol, SymbolKind};
use repowalk_core::refs;

/// How many use sites the usage strip lists before it defers to the panel.
const MAX_USE_LINKS: usize = 6;

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        hint(
            ui,
            "Open a repository first — the reading view explains its files.",
        );
        return;
    };
    let index_key = Arc::as_ptr(&idx) as usize;
    let Some(file) = current_file(app) else {
        hint(
            ui,
            "Open a file (Ctrl+P or the Explorer), then press Ctrl+E for its reading view.",
        );
        return;
    };

    egui::ScrollArea::vertical()
        .id_salt("reading-view")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            file_header(ui, app, &idx, &file, index_key);

            theme::section_header(ui, "Symbols");
            symbol_list(ui, app, &idx, &file);

            theme::section_header(ui, "Reading order");
            reading_order(ui, &idx, &file);

            theme::section_header(ui, "Selected symbol");
            if let Some(sym) = selected_symbol(app, &idx, &file) {
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {}",
                        sym.name,
                        explain::kind_label(sym.kind)
                    ))
                    .strong()
                    .color(theme::text_primary()),
                );
                explain::symbol_body(ui, app, &idx, &sym);
            } else {
                hint(ui, "This file has no indexed symbols to explain.");
            }

            theme::section_header(ui, "Usage");
            usage_strip(ui, app, &idx, &file);

            theme::section_header(ui, "Open");
            footer(ui, app, &idx, &file);

            ui.add_space(theme::space_6());
        });
}

/// The file this page is about: the open document, else the selected symbol's
/// file, else a selected file.
fn current_file(app: &App) -> Option<String> {
    if let Some(file) = &app.open_file {
        return Some(file.clone());
    }
    match &app.selection {
        Some(Selection::File(file)) => Some(file.clone()),
        Some(Selection::Symbol(id)) => app
            .index
            .as_ref()?
            .symbols
            .iter()
            .find(|s| s.id == *id)
            .map(|s| s.file.clone()),
        None => None,
    }
}

/// The symbols of `file`, in source order.
fn file_symbols<'a>(idx: &'a Index, file: &str) -> Vec<&'a Symbol> {
    let mut symbols: Vec<&Symbol> = idx.symbols.iter().filter(|s| s.file == file).collect();
    symbols.sort_by_key(|s| s.start_line);
    symbols
}

fn file_header(ui: &mut egui::Ui, app: &App, idx: &Index, file: &str, index_key: usize) {
    let name = std::path::Path::new(file)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| file.to_string());
    let entry = idx.files.iter().find(|f| f.path == file);
    let lines = entry.map(|f| f.lines).unwrap_or(0);
    let lang = entry.map(|f| f.lang.as_str()).unwrap_or("unknown");
    let symbols = file_symbols(idx, file).len();

    ui.add_space(theme::space_2());
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(name)
                .size(theme::FONT_HEADING)
                .strong()
                .color(theme::text_primary()),
        );
        ui.label(
            egui::RichText::new(format!(
                "{lines} lines · {lang} · {symbols} symbols{}",
                if entry.is_some_and(|f| f.is_entrypoint) {
                    " · entrypoint"
                } else {
                    ""
                }
            ))
            .size(theme::FONT_SMALL)
            .color(theme::text_muted()),
        );
    });
    ui.label(
        egui::RichText::new(file)
            .monospace()
            .size(theme::FONT_SMALL)
            .color(theme::text_secondary()),
    );

    // Health verdict, read from the same cached metrics the Health panel uses.
    ui.add_space(theme::space_1());
    ui.horizontal_wrapped(|ui| {
        for (text, color) in health_chips(app, idx, file) {
            ui.label(
                egui::RichText::new(text)
                    .size(theme::FONT_SMALL)
                    .color(color),
            );
        }
    });

    // Where this file sits in the recommended reading order.
    if let Some((rank, total, why)) = tour_rank(ui, idx, file, index_key) {
        ui.add_space(theme::space_1());
        ui.label(
            egui::RichText::new(format!("Read #{rank} of {total} · {why}"))
                .size(theme::FONT_SMALL)
                .color(theme::text_secondary()),
        );
    }
    ui.add_space(theme::space_2());
}

/// One-line health verdict chips derived from the cached v1 metrics (god file,
/// size rank, call cycle, caller magnet). Never invents a finding.
fn health_chips(app: &App, idx: &Index, file: &str) -> Vec<(String, egui::Color32)> {
    let lines = idx
        .files
        .iter()
        .find(|f| f.path == file)
        .map(|f| f.lines)
        .unwrap_or(0);
    let mut chips = Vec::new();
    if let Some(metrics) = &app.cached_metrics {
        if metrics.god_files.iter().any(|g| g == file) {
            chips.push((format!("god file · {lines} lines"), theme::danger()));
        } else if metrics.top_files.iter().any(|(p, _)| p == file) {
            chips.push((format!("large file · {lines} lines"), theme::warning()));
        }
        let ids: HashSet<&str> = idx
            .symbols
            .iter()
            .filter(|s| s.file == file)
            .map(|s| s.id.as_str())
            .collect();
        if metrics
            .cycles
            .iter()
            .any(|cycle| cycle.iter().any(|id| ids.contains(id.as_str())))
        {
            chips.push(("in a call cycle".to_string(), theme::danger()));
        }
        if let Some((id, callers)) = metrics
            .fan_in
            .iter()
            .filter(|(id, _)| ids.contains(id.as_str()))
            .max_by_key(|(_, callers)| *callers)
        {
            if *callers >= 5 {
                let name = idx
                    .symbols
                    .iter()
                    .find(|s| s.id == *id)
                    .map(|s| s.name.as_str())
                    .unwrap_or(id);
                chips.push((format!("{name} ← {callers} callers"), theme::accent()));
            }
        }
    }
    if chips.is_empty() {
        chips.push((format!("{lines} lines · no health flags"), theme::success()));
    }
    chips
}

/// The file's place in `tour::tour`, cached per index so the whole-repo tour is
/// not recomputed on every repaint. Returns `(rank, total, why)`.
fn tour_rank(
    ui: &egui::Ui,
    idx: &Index,
    file: &str,
    index_key: usize,
) -> Option<(usize, usize, String)> {
    #[derive(Clone)]
    struct Cache {
        key: (usize, usize),
        items: Vec<(String, String)>,
    }
    let id = egui::Id::unique("reading-view-tour");
    let key = (index_key, idx.files.len());
    let items = match ui.ctx().data(|d| d.get_temp::<Cache>(id)) {
        Some(cache) if cache.key == key => cache.items,
        _ => {
            let items: Vec<(String, String)> =
                repowalk_core::tour::tour(idx, idx.files.len().max(1))
                    .into_iter()
                    .map(|item| (item.path, item.why))
                    .collect();
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    id,
                    Cache {
                        key,
                        items: items.clone(),
                    },
                )
            });
            items
        }
    };
    let total = items.len();
    items
        .iter()
        .position(|(path, _)| path == file)
        .map(|rank| (rank + 1, total, items[rank].1.clone()))
}

/// Every symbol in the file, clickable, with its one-line signature.
fn symbol_list(ui: &mut egui::Ui, app: &mut App, idx: &Index, file: &str) {
    let symbols = file_symbols(idx, file);
    if symbols.is_empty() {
        hint(ui, "No symbols were indexed for this file.");
        return;
    }
    for sym in symbols {
        let selected = matches!(&app.selection, Some(Selection::Symbol(id)) if id == &sym.id);
        let label = format!(
            "{:>4}  {}  {}",
            sym.start_line,
            explain::kind_label(sym.kind),
            sym.name
        );
        if ui
            .selectable_label(
                selected,
                egui::RichText::new(label).monospace().color(if selected {
                    theme::accent()
                } else {
                    theme::text_primary()
                }),
            )
            .clicked()
        {
            app.select_in_view(Selection::Symbol(sym.id.clone()));
        }
        if !sym.signature.is_empty() {
            ui.label(
                egui::RichText::new(sym.signature.trim())
                    .monospace()
                    .size(theme::FONT_SMALL)
                    .color(theme::text_muted()),
            );
        }
    }
}

/// A numbered, source-order reading path through the file's top-level items.
fn reading_order(ui: &mut egui::Ui, idx: &Index, file: &str) {
    let top: Vec<&Symbol> = file_symbols(idx, file)
        .into_iter()
        .filter(|s| s.container.is_none())
        .collect();
    if top.is_empty() {
        hint(ui, "No top-level items to order.");
        return;
    }
    for (i, sym) in top.iter().enumerate() {
        let summary = first_sentence(&sym.doc);
        let text = if summary.is_empty() {
            format!("{}. {} (line {})", i + 1, sym.name, sym.start_line)
        } else {
            format!(
                "{}. {} (line {}) — {}",
                i + 1,
                sym.name,
                sym.start_line,
                summary
            )
        };
        ui.label(
            egui::RichText::new(text)
                .size(theme::FONT_SMALL)
                .color(theme::text_secondary()),
        );
    }
}

fn first_sentence(doc: &str) -> String {
    doc.lines()
        .next()
        .unwrap_or_default()
        .trim()
        .trim_end_matches('.')
        .to_string()
}

/// The symbol the detail section explains: the current selection when it lives
/// in this file, else the first callable, else the first symbol.
fn selected_symbol(app: &App, idx: &Index, file: &str) -> Option<Symbol> {
    if let Some(Selection::Symbol(id)) = &app.selection {
        if let Some(sym) = idx.symbols.iter().find(|s| s.id == *id && s.file == file) {
            return Some(sym.clone());
        }
    }
    let symbols = file_symbols(idx, file);
    symbols
        .iter()
        .find(|s| {
            matches!(
                s.kind,
                SymbolKind::Function | SymbolKind::Method | SymbolKind::Class
            )
        })
        .or_else(|| symbols.first())
        .map(|s| (*s).clone())
}

/// Resolved vs name-only reference counts (the same split the CLI `refs`
/// command and the Usage panel show), with a few jump links.
fn usage_strip(ui: &mut egui::Ui, app: &mut App, idx: &Index, file: &str) {
    let Some(sym) = selected_symbol(app, idx, file) else {
        hint(
            ui,
            "No symbol selected, so there are no references to show.",
        );
        return;
    };
    let Some(analysis): Option<Arc<Analysis>> = app.analysis.clone() else {
        hint(
            ui,
            "Usage needs the v2 analysis (still loading, or unavailable for this language).",
        );
        return;
    };
    let set = refs::references_for_symbol(&analysis, &sym.id, &sym.name);
    if set.is_empty() {
        hint(ui, &format!("No references found for {}.", sym.name));
        return;
    }
    ui.label(
        egui::RichText::new(format!(
            "{} resolved · {} name-only for {}",
            set.resolved.len(),
            set.by_name.len(),
            sym.name
        ))
        .size(theme::FONT_SMALL)
        .color(theme::text_secondary()),
    );

    let mut shown = 0;
    for site in set.resolved.iter().take(MAX_USE_LINKS) {
        shown += 1;
        if ui
            .link(
                egui::RichText::new(format!("{}:{}", site.file, site.line))
                    .monospace()
                    .size(theme::FONT_SMALL),
            )
            .clicked()
        {
            app.goto_file(site.file.clone(), Some(site.line), None);
        }
    }
    for site in set.by_name.iter().take(MAX_USE_LINKS.saturating_sub(shown)) {
        ui.label(
            egui::RichText::new(format!("{}:{} (name-only ?)", site.file, site.line))
                .monospace()
                .size(theme::FONT_SMALL)
                .color(theme::text_muted()),
        )
        .on_hover_text("unresolved use — matched by name, not a confirmed reference");
    }
}

/// Jump targets: the selected symbol's CFG/types, this file's flow, the source.
fn footer(ui: &mut egui::Ui, app: &mut App, idx: &Index, file: &str) {
    let selected = selected_symbol(app, idx, file);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("Open CFG")
            .on_hover_text("control-flow diagram for the selected symbol")
            .clicked()
        {
            focus_symbol(app, selected.as_ref());
            app.diagrams.tab = DiagramsTab::Control;
            app.set_mode(Mode::Diagrams);
        }
        if ui
            .button("Open Types")
            .on_hover_text("type diagram, centred on the selected symbol")
            .clicked()
        {
            focus_symbol(app, selected.as_ref());
            app.diagrams.tab = DiagramsTab::Types;
            app.set_mode(Mode::Diagrams);
        }
        if ui
            .button("Flow for this file")
            .on_hover_text("start an A→B trace from this file's first function")
            .clicked()
        {
            if let Some(sym) = &selected {
                app.trace = Some((sym.id.clone(), String::new()));
                app.flow.pick = crate::app::TracePick::PickB;
            }
            app.set_mode(Mode::Flow);
        }
        if ui.button("Open source").clicked() {
            app.set_mode(Mode::Text);
        }
    });
}

/// Point the shared selection at `sym` without leaving the current mode; the
/// diagram views read `App::selection`, so their first frame is centred on it.
fn focus_symbol(app: &mut App, sym: Option<&Symbol>) {
    if let Some(sym) = sym {
        app.selection = Some(Selection::Symbol(sym.id.clone()));
    }
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(theme::FONT_SMALL)
            .color(theme::text_muted()),
    );
}
