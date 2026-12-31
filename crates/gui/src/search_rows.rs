//! Shared search results for palette, keyboard navigation and sidebar rendering.
//! Keep row ordering and declaration identity independent of the desktop shell.
use repowalk_core::model::{Index, Symbol};
use repowalk_core::search::{self, Hit};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Symbol(String),
    File(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    FanIn,
    Loc,
    Name,
}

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
pub(crate) fn rows<'a>(
    idx: &'a Index,
    query: &str,
    regex: bool,
    sort: SortBy,
    metrics: Option<&repowalk_core::metrics::Metrics>,
) -> (Vec<Row<'a>>, bool) {
    if !query.trim().is_empty() {
        return query_rows(idx, query, regex);
    }

    let fan_in: HashMap<_, _> = metrics
        .iter()
        .flat_map(|m| m.fan_in.iter())
        .map(|(id, count)| (id.as_str(), *count))
        .collect();
    let mut symbols: Vec<_> = idx
        .symbols
        .iter()
        .map(|symbol| (symbol, fan_in.get(symbol.id.as_str()).copied().unwrap_or(0)))
        .collect();
    match sort {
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
    let rows = symbols
        .into_iter()
        .take(MAX_SYMBOLS)
        .map(|(s, fan)| Row::Symbol(s, fan))
        .collect();
    (rows, false)
}
