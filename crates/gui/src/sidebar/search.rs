//! Fuzzy search box + results + sortable symbol list. OWNER: RSK-16.
use eframe::egui;

use crate::app::{App, Selection, SortBy};
use crate::search_rows::{rows, Row};
use crate::sidebar::{data_row, Meta};
use crate::theme;
use repowalk_core::model::Index;
use repowalk_core::search::Hit;
use std::sync::Arc;

#[cfg(test)]
pub(crate) use crate::search_rows::find;

// Cache only labels and hit metadata. A weak pointer prevents address reuse
// from matching a new index without holding the previous project in memory.
struct Display {
    index: std::sync::Weak<Index>,
    metrics: Option<std::sync::Weak<repowalk_core::metrics::Metrics>>,
    query: String,
    regex: bool,
    sort: SortBy,
    invalid: bool,
    rows: Vec<DisplayRow>,
}
enum DisplayRow {
    Hit(Hit, Option<String>),
    Symbol(String, String, usize),
}
impl DisplayRow {
    fn selection(&self) -> Selection {
        match self {
            Self::Hit(hit, None) => Selection::File(hit.path.clone()),
            Self::Hit(hit, Some(_)) => Selection::Symbol(hit.target.clone()),
            Self::Symbol(id, _, _) => Selection::Symbol(id.clone()),
        }
    }
}

fn display(ctx: &egui::Context, app: &App, idx: &Arc<Index>) -> Arc<Display> {
    let id = egui::Id::unique("sidebar-search-rows");
    let index = Arc::downgrade(idx);
    let metrics = app.cached_metrics.as_ref().map(Arc::downgrade);
    if let Some(cache) = ctx.data_mut(|d| d.get_temp::<Arc<Display>>(id)) {
        let same_metrics = match (&cache.metrics, &metrics) {
            (None, None) => true,
            (Some(a), Some(b)) => a.ptr_eq(b),
            _ => false,
        };
        if cache.index.ptr_eq(&index)
            && same_metrics
            && cache.query == app.query
            && cache.regex == app.search_regex
            && cache.sort == app.sort
        {
            return cache;
        }
    }
    let (items, invalid) = rows(
        idx,
        &app.query,
        app.search_regex,
        app.sort,
        app.cached_metrics.as_deref(),
    );
    let rows = items
        .into_iter()
        .map(|r| match r {
            Row::Hit(hit, sym) => DisplayRow::Hit(hit, sym.map(|s| s.name.clone())),
            Row::Symbol(s, fan) => DisplayRow::Symbol(s.id.clone(), s.name.clone(), fan),
        })
        .collect();
    let cache = Arc::new(Display {
        index,
        metrics,
        query: app.query.clone(),
        regex: app.search_regex,
        sort: app.sort,
        invalid,
        rows,
    });
    ctx.data_mut(|d| d.insert_temp(id, cache.clone()));
    cache
}

pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        return;
    };

    theme::section_header(ui, "Search");
    if ui
        .selectable_label(app.search_regex, "Regex (.*)")
        .clicked()
    {
        app.search_regex = !app.search_regex;
        app.list_cursor = 0;
        app.search_focus = true;
    }
    let box_resp = egui::TextEdit::singleline(&mut app.query)
        .id(egui::Id::unique("search-box"))
        .margin(egui::Margin::symmetric(
            theme::space_2() as i8,
            theme::space_1() as i8,
        ))
        .hint_text(if app.search_regex {
            "symbol or path pattern"
        } else {
            "fuzzy search — press / to focus"
        })
        .desired_width(ui.available_width())
        .show(ui);
    if box_resp.response.changed() {
        app.list_cursor = 0;
    }
    if ui.link("Find evidence").clicked() {
        app.atlas.finder.start(&app.query);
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
fn results(ui: &mut egui::Ui, app: &mut App, idx: &Arc<Index>) {
    let data = display(ui.ctx(), app, idx);
    let hits = &data.rows;
    if data.invalid {
        ui.colored_label(theme::warning(), "Invalid regex. Matching literally.");
    }
    if hits.is_empty() {
        ui.add_space(theme::space_2());
        muted(ui, &format!("no matches for “{}”", app.query.trim()));
        return;
    }

    ui.weak(format!("{} matches", hits.len()));
    let cap = ui.available_height().max(theme::row_height() * 3.0);
    egui::ScrollArea::vertical()
        .id_salt("search-results")
        .max_height(cap)
        .show(ui, |ui| {
            for (i, row) in hits.iter().enumerate() {
                let DisplayRow::Hit(hit, sym) = row else {
                    continue;
                };
                let sel = row.selection();
                let (name, loc) = match sym {
                    Some(s) => (
                        egui::RichText::new(s).strong(),
                        Some(format!("{}:{}", hit.path, hit.line)),
                    ),
                    None => (egui::RichText::new(&hit.path).strong(), None),
                };
                let selected = app.selection.as_ref() == Some(&sel) || i == app.list_cursor;
                let meta = loc.as_deref().map(Meta::muted);
                let resp = data_row(ui, selected, ("search-hit", i), name, meta)
                    .on_hover_text("Click to open source. Double-click to focus in Graph.");
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        format!("Open {}", hit.target),
                    )
                });
                resp.context_menu(|ui| {
                    if ui.button("Explore in Atlas").clicked() {
                        app.selection = Some(sel.clone());
                        app.set_mode(crate::app::Mode::Atlas);
                        ui.close();
                    }
                    if ui.button("Focus in Graph").clicked() {
                        app.focus_in_graph(sel.clone());
                        ui.close();
                    }
                    if let Selection::Symbol(id) = &sel {
                        if ui.button("Find call sites").clicked() {
                            app.show_call_sites(id);
                            ui.close();
                        }
                    }
                });
                if resp.double_clicked() {
                    app.focus_in_graph(sel);
                } else if resp.clicked() {
                    app.list_cursor = i;
                    app.select(sel);
                }
                if sym.is_some() && app.selection.as_ref() == Some(&row.selection()) {
                    if ui.small_button("Focus in Graph").clicked() {
                        app.focus_in_graph(row.selection());
                    }
                    if app.analysis.is_some()
                        && ui.small_button("Show resolved call sites").clicked()
                    {
                        if let Selection::Symbol(id) = row.selection() {
                            app.show_resolved_call_sites(&id);
                        }
                    }
                }
            }
        });
}

/// Symbol browser: sort control on top, fan-in badges on the right. The j/k
/// cursor row (`app.list_cursor`) stays highlighted like the selection.
fn symbols(ui: &mut egui::Ui, app: &mut App, idx: &Arc<Index>) {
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

    let data = display(ui.ctx(), app, idx);
    let rows = &data.rows;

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
                let DisplayRow::Symbol(_, name, fan) = row else {
                    continue;
                };
                let sel = row.selection();
                let selected = app.selection.as_ref() == Some(&sel) || i == app.list_cursor;
                let fan_text = fan.to_string();
                let meta = if *fan > 0 {
                    Meta::badge(&fan_text)
                } else {
                    Meta::muted("0")
                };
                let resp = data_row(ui, selected, ("symbol-row", i), name, Some(meta));
                if resp.double_clicked() {
                    app.focus_in_graph(sel);
                } else if resp.clicked() {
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
