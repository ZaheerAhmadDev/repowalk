//! Fuzzy search box + results + sortable symbol list. OWNER: RSK-16.
use eframe::egui;

use crate::app::{App, Selection, SortBy};
use crate::sidebar::{data_row, Meta};
use crate::theme;
use repowalk_core::model::{Index, Symbol};
use repowalk_core::search::{self, Hit};
use std::collections::HashMap;
use std::sync::Arc;

/// Fuzzy hits shown while a query is typed.
const MAX_HITS: usize = 20;
/// Symbol rows shown in the browsable list.
const MAX_SYMBOLS: usize = 50;

pub(crate) enum Row<'a> {
    Hit(Hit, Option<&'a Symbol>),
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

/// Regex search covers symbol names and file paths in index order. A bad
/// pattern degrades to literal substring matching and reports `true` so the
/// panel can say so inline instead of failing silently.
pub(crate) fn query_rows<'a>(idx: &'a Index, query: &str, regex: bool) -> (Vec<Row<'a>>, bool) {
    let query = query.trim();
    if !regex || query.is_empty() {
        let rows = search::search_rows(idx, query, MAX_HITS, None)
            .into_iter()
            .map(|(hit, s)| Row::Hit(hit, s))
            .collect();
        return (rows, false);
    }
    let pattern = regex::RegexBuilder::new(query)
        .case_insensitive(true)
        .build();
    let literal = query.to_lowercase();
    let matches = |text: &str| match &pattern {
        Ok(regex) => regex.is_match(text),
        Err(_) => text.to_lowercase().contains(&literal),
    };
    let symbols = idx
        .symbols
        .iter()
        .filter(|symbol| matches(&symbol.name))
        .map(|symbol| {
            Row::Hit(
                Hit {
                    target: symbol.id.clone(),
                    path: symbol.file.clone(),
                    line: symbol.start_line,
                    score: 0.0,
                },
                Some(symbol),
            )
        });
    let files = idx
        .files
        .iter()
        .filter(|file| matches(&file.path))
        .map(|file| {
            Row::Hit(
                Hit {
                    target: file.path.clone(),
                    path: file.path.clone(),
                    line: 0,
                    score: 0.0,
                },
                None,
            )
        });
    (
        symbols.chain(files).take(MAX_HITS).collect(),
        pattern.is_err(),
    )
}

#[cfg(test)]
pub(crate) fn find(idx: &Index, query: &str, regex: bool) -> (Vec<Hit>, bool) {
    let (rows, invalid) = query_rows(idx, query, regex);
    let hits = rows
        .into_iter()
        .map(|row| match row {
            Row::Hit(hit, _) => hit,
            Row::Symbol(..) => unreachable!(),
        })
        .collect();
    (hits, invalid)
}

#[test]
fn matching_a_second_declaration_on_the_same_line_keeps_its_label() {
    let mut idx = Index::new(".");
    for name in ["first", "second"] {
        idx.symbols.push(Symbol {
            id: "items.rs:1".into(),
            file: "items.rs".into(),
            start_line: 1,
            end_line: 1,
            name: name.into(),
            kind: repowalk_core::model::SymbolKind::Function,
            signature: String::new(),
            doc: String::new(),
            container: None,
        });
    }
    for (query, regex) in [("second", false), ("^second$", true)] {
        let (rows, invalid) = query_rows(&idx, query, regex);
        assert!(!invalid);
        assert!(matches!(&rows[..], [Row::Hit(_, Some(s))] if s.name == "second"));
    }
}

/// The rows in display order, shared by mouse and keyboard activation.
pub(crate) fn rows<'a>(app: &App, idx: &'a Index) -> Vec<Row<'a>> {
    if !app.query.trim().is_empty() {
        return query_rows(idx, &app.query, app.search_regex).0;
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
    let (items, invalid) = if app.query.trim().is_empty() {
        (rows(app, idx), false)
    } else {
        query_rows(idx, &app.query, app.search_regex)
    };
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
