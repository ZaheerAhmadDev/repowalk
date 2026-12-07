//! Fuzzy search box + results + sortable symbol list. OWNER: RSK-16.
use eframe::egui;

use crate::app::{App, Selection, SortBy};
use crate::sidebar::{data_row, Meta};
use crate::theme;
use repowalk_core::model::{Index, Symbol};
use repowalk_core::search;
use std::collections::HashMap;

/// Fuzzy hits shown while a query is typed.
const MAX_HITS: usize = 20;
/// Symbol rows shown in the browsable list.
const MAX_SYMBOLS: usize = 50;

pub(crate) enum Row<'a> {
    Hit(search::Hit, Option<&'a Symbol>),
    Symbol(&'a Symbol, usize),
}

impl Row<'_> {
    pub(crate) fn selection(&self) -> Selection {
        match self {
            Self::Hit(hit, None) => Selection::File(hit.path.clone()),
            Self::Hit(_, Some(symbol)) | Self::Symbol(symbol, _) => {
                Selection::Symbol(symbol.id.clone())
            }
        }
    }
}

/// The rows in display order, shared by mouse and keyboard activation.
pub(crate) fn rows<'a>(app: &App, idx: &'a Index) -> Vec<Row<'a>> {
    if !app.query.trim().is_empty() {
        return search::search(idx, &app.query, MAX_HITS)
            .into_iter()
            .map(|hit| {
                let symbol = idx.symbols.iter().find(|s| s.id == hit.target);
                Row::Hit(hit, symbol)
            })
            .collect();
    }

    let fan_in: HashMap<_, _> = app
        .cached_metrics
        .iter()
        .flat_map(|m| m.fan_in.iter())
        .map(|(id, count)| (id.as_str(), *count))
        .collect();
    let mut symbols: Vec<_> = idx
        .symbols
        .iter()
        .map(|symbol| (symbol, fan_in.get(symbol.id.as_str()).copied().unwrap_or(0)))
        .collect();
    match app.sort {
        SortBy::FanIn => {
            symbols.sort_by(|(a, ac), (b, bc)| bc.cmp(ac).then_with(|| a.id.cmp(&b.id)))
        }
        SortBy::Name => symbols.sort_by(|(a, _), (b, _)| a.name.cmp(&b.name)),
        SortBy::Loc => {
            let lines: HashMap<_, _> = idx
                .files
                .iter()
                .map(|f| (f.path.as_str(), f.lines))
                .collect();
            symbols.sort_by_key(|(s, _)| {
                (
                    lines.get(s.file.as_str()).copied().unwrap_or(0),
                    s.id.as_str(),
                )
            });
        }
    }
    symbols
        .into_iter()
        .take(MAX_SYMBOLS)
        .map(|(s, fan)| Row::Symbol(s, fan))
        .collect()
}

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        return;
    };

    theme::section_header(ui, "Search");
    let box_resp = egui::TextEdit::singleline(&mut app.query)
        .id(egui::Id::new("search-box"))
        .hint_text("fuzzy search — press / to focus")
        .desired_width(ui.available_width())
        .show(ui);
    if box_resp.response.changed() {
        app.list_cursor = 0;
    }
    if app.search_focus {
        app.search_focus = false;
        box_resp.response.request_focus();
    }

    if app.query.trim().is_empty() {
        symbols(ui, app, &idx);
    } else {
        results(ui, app, &idx);
    }
}

/// Fuzzy hits: bold name left, muted `path:line` right.
fn results(ui: &mut egui::Ui, app: &mut App, idx: &Index) {
    let hits = rows(app, idx);
    if hits.is_empty() {
        ui.add_space(theme::space_2());
        muted(ui, &format!("no matches for “{}”", app.query.trim()));
        return;
    }

    let cap = ui.available_height().max(theme::row_height() * 3.0);
    egui::ScrollArea::vertical()
        .id_salt("search-results")
        .max_height(cap)
        .show(ui, |ui| {
            for (i, row) in hits.iter().enumerate() {
                let Row::Hit(hit, sym) = row else { continue };
                let sel = row.selection();
                let (name, loc) = match sym {
                    Some(s) => (
                        egui::RichText::new(&s.name).strong(),
                        Some(format!("{}:{}", hit.path, hit.line)),
                    ),
                    None => (egui::RichText::new(&hit.path).strong(), None),
                };
                let selected = app.selection.as_ref() == Some(&sel) || i == app.list_cursor;
                let meta = loc.as_deref().map(Meta::muted);
                let resp = data_row(ui, selected, ("search-hit", i), name, meta);
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        true,
                        format!("Open {}", hit.target),
                    )
                });
                if resp.clicked() {
                    app.list_cursor = i;
                    app.select(sel.clone());
                }
                if sym.is_some() && app.selection.as_ref() == Some(&sel) {
                    if ui.small_button("Focus in Graph").clicked() {
                        crate::graph::render::request_focus(ui.ctx());
                        app.set_mode(crate::app::Mode::Graph);
                    }
                    if app.analysis.is_some()
                        && ui.small_button("Show resolved call sites").clicked()
                    {
                        crate::usage::show_call_sites(ui.ctx(), app);
                    }
                }
            }
        });
}

/// Symbol browser: sort control on top, fan-in badges on the right. The j/k
/// cursor row (`app.list_cursor`) stays highlighted like the selection.
fn symbols(ui: &mut egui::Ui, app: &mut App, idx: &Index) {
    theme::section_header(ui, "Symbols");
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{} symbols", idx.symbols.len()))
                .size(theme::FONT_SMALL)
                .color(theme::text_muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = match app.sort {
                SortBy::FanIn => "fan-in",
                SortBy::Loc => "LOC",
                SortBy::Name => "name",
            };
            egui::ComboBox::from_id_salt("symbol-sort")
                .selected_text(
                    egui::RichText::new(label)
                        .size(theme::FONT_SMALL)
                        .color(theme::text_secondary()),
                )
                .width(88.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.sort, SortBy::FanIn, "fan-in");
                    ui.selectable_value(&mut app.sort, SortBy::Loc, "LOC");
                    ui.selectable_value(&mut app.sort, SortBy::Name, "name");
                });
        });
    });

    let rows = rows(app, idx);

    if rows.is_empty() {
        muted(ui, "no symbols indexed");
        return;
    }

    let cap = ui.available_height().max(theme::row_height() * 3.0);
    egui::ScrollArea::vertical()
        .id_salt("symbol-list")
        .max_height(cap)
        .show(ui, |ui| {
            for (i, row) in rows.iter().enumerate() {
                let Row::Symbol(symbol, fan) = row else {
                    continue;
                };
                let name = &symbol.name;
                let sel = row.selection();
                let selected = app.selection.as_ref() == Some(&sel) || i == app.list_cursor;
                let fan_text = fan.to_string();
                let meta = if *fan > 0 {
                    Meta::badge(&fan_text)
                } else {
                    Meta::muted("0")
                };
                let resp = data_row(ui, selected, ("symbol-row", i), name, Some(meta));
                if resp.clicked() {
                    app.list_cursor = i;
                    app.select(sel);
                }
            }
        });
}

// ── Symbol-list helpers ─────────────────────────────────────────────────────

fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(theme::FONT_SMALL)
            .color(theme::text_muted()),
    );
}
