//! Fuzzy subsequence search over symbol names + file paths (plan §7.5).
//! OWNER: RSK-8. Deterministic fzf-style scoring:
//! +4 substring, +2 whole name, +2 subsequence, +1 consecutive/word-boundary,
//! +0.5 doc/path hit, +0.25 best verbatim declaration per directory.
use crate::model::{Index, Symbol};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hit {
    pub target: String, // symbol id or file path
    pub path: String,
    pub line: usize,
    pub score: f64,
}

/// Score `query` against one name: returns None if query is not a subsequence
/// of name (case-insensitive). Scoring per plan §7.5.
fn score_name(name: &str, query: &str, query_lower: &str) -> Option<f64> {
    let mut score = 0.0;
    let lower = name.to_lowercase();
    if lower.contains(query_lower) {
        score += 4.0;
        // An exact match should beat an otherwise tied prefix even when the
        // longer name also receives both documentation and path bonuses.
        if lower == query_lower {
            score += 2.0;
        }
    }
    let name_chars: Vec<char> = name.chars().collect();
    let query_chars: Vec<char> = query.chars().collect();
    let mut positions = Vec::with_capacity(query_chars.len());
    let mut qi = 0;
    for (i, c) in name_chars.iter().enumerate() {
        let Some(&next) = query_chars.get(qi) else {
            break;
        };
        let matches = if c.is_ascii() && next.is_ascii() {
            c.eq_ignore_ascii_case(&next)
        } else {
            c.to_lowercase().eq(next.to_lowercase())
        };
        if matches {
            positions.push(i);
            qi += 1;
        }
    }
    if qi < query_chars.len() {
        return None;
    }
    score += 2.0;
    for w in positions.windows(2) {
        if w[1] == w[0] + 1 {
            score += 1.0;
        }
    }
    for &p in &positions {
        if p == 0 {
            score += 1.0;
        } else {
            let prev = name_chars[p - 1];
            let curr = name_chars[p];
            let sep = matches!(prev, '_' | '-' | '/' | '.' | ' ');
            let camel = prev.is_lowercase() && curr.is_uppercase();
            if sep || camel {
                score += 1.0;
            }
        }
    }
    Some(score)
}

fn symbol_hit(sym: &Symbol, query: &str, query_lower: &str) -> Option<Hit> {
    let mut score = score_name(&sym.name, query, query_lower)?;
    if !sym.doc.is_empty() && sym.doc.to_lowercase().contains(query_lower) {
        score += 0.5;
    }
    if sym.file.to_lowercase().contains(query_lower) {
        score += 0.5;
    }
    Some(Hit {
        target: sym.id.clone(),
        path: sym.file.clone(),
        line: sym.start_line,
        score,
    })
}

/// Top `limit` hits for `query`, sorted score desc (ties broken by target asc).
/// Empty query returns no hits. Covers symbols AND files, case-insensitive.
pub fn search(idx: &Index, query: &str, limit: usize) -> Vec<Hit> {
    search_scoped(idx, query, limit, None)
}

/// With a file scope, score only that file's symbols. Filtering the global
/// top hits afterwards would discard equally named declarations in later files.
pub fn search_scoped(idx: &Index, query: &str, limit: usize, file: Option<&str>) -> Vec<Hit> {
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let query_lower = query.to_lowercase();
    let mut hits: Vec<Hit> = Vec::new();
    let mut representatives = std::collections::BTreeMap::<&str, usize>::new();
    for sym in &idx.symbols {
        if file.is_some_and(|path| path != sym.file) {
            continue;
        }
        if let Some(hit) = symbol_hit(sym, query, &query_lower) {
            // Prefer one exact-spelling declaration per directory. A folder
            // full of near-identical examples should not crowd out another
            // package. Keep higher scores and deterministic target ordering.
            if file.is_none() && sym.name == query {
                let directory = sym.file.rsplit_once('/').map_or("", |(dir, _)| dir);
                representatives
                    .entry(directory)
                    .and_modify(|index| {
                        let best = &hits[*index];
                        if hit.score > best.score
                            || (hit.score == best.score && hit.target < best.target)
                        {
                            *index = hits.len();
                        }
                    })
                    .or_insert(hits.len());
            }
            hits.push(hit);
        }
    }
    if file.is_none() {
        // This bonus cannot override the half-point documentation/path bonus.
        for index in representatives.into_values() {
            hits[index].score += 0.25;
        }
        for file in &idx.files {
            if let Some(score) = score_name(&file.path, query, &query_lower) {
                hits.push(Hit {
                    target: file.path.clone(),
                    path: file.path.clone(),
                    line: 0,
                    score,
                });
            }
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap()
            .then_with(|| a.target.cmp(&b.target))
    });
    hits.truncate(limit);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FileEntry, Symbol, SymbolKind};

    #[test]
    fn matches_non_ascii_case_in_symbols_and_paths() {
        let mut idx = fixture();
        idx.symbols[0].name = "Éclair".into();
        idx.files[0].path = "src/Éclair.rs".into();
        for query in ["écl", "ÉCL", "éa"] {
            let hits = search(&idx, query, 20);
            assert_eq!(hits.len(), 2, "{query}: {hits:?}");
        }
    }

    fn fixture() -> Index {
        let mut idx = Index::new("/repo");
        idx.files.push(FileEntry {
            path: "src/foo_helper.rs".into(),
            lang: "rust".into(),
            lines: 10,
            mtime: 0,
            is_entrypoint: false,
        });
        idx.symbols.push(Symbol {
            id: "src/foo_helper.rs:1".into(),
            name: "foobar".into(),
            kind: SymbolKind::Function,
            signature: "fn foobar()".into(),
            doc: String::new(),
            start_line: 1,
            end_line: 3,
            container: None,
            file: "src/foo_helper.rs".into(),
        });
        idx.symbols.push(Symbol {
            id: "src/other.rs:5".into(),
            name: "baz_f_o_o_qux".into(),
            kind: SymbolKind::Function,
            signature: "fn baz_f_o_o_qux()".into(),
            doc: String::new(),
            start_line: 5,
            end_line: 7,
            container: None,
            file: "src/other.rs".into(),
        });
        idx
    }

    #[test]
    fn whole_name_survives_the_limit_despite_prefix_metadata() {
        let mut idx = fixture();
        let mut exact = idx.symbols.remove(0);
        exact.name = "go".into();
        exact.file = "ui/map.rs".into();
        exact.id = "ui/map.rs:1".into();
        for i in 0..24 {
            let mut prefix = exact.clone();
            prefix.name = format!("golden_test_{i}");
            prefix.file = "tests/golden.rs".into();
            prefix.id = format!("tests/golden.rs:{}", i + 1);
            prefix.start_line = i + 1;
            prefix.doc = "Go test".into();
            idx.symbols.push(prefix);
        }
        idx.symbols.push(exact);
        let hits = search(&idx, "GO", 20);
        assert_eq!(hits[0].target, "ui/map.rs:1");
        assert!(hits[0].score > hits[1].score);
    }

    #[test]
    fn exact_spelling_surfaces_a_representative_per_folder_before_truncation() {
        let mut idx = Index::new("/repo");
        let template = &fixture().symbols[0];
        for (file, name) in [
            ("other/private.go", "run"),
            ("lib/sub/b.go", "Run"),
            ("lib/sub/a.go", "Run"),
            ("lib/sub/c.go", "Run"),
            ("web/service.go", "Run"),
        ] {
            idx.symbols.push(Symbol {
                name: name.into(),
                file: file.into(),
                id: format!("{file}:1"),
                ..template.clone()
            });
        }
        let leaders = |idx: &Index| {
            search(idx, "Run", 2)
                .into_iter()
                .map(|h| h.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(leaders(&idx), ["lib/sub/a.go", "web/service.go"]);
        idx.symbols.reverse();
        assert_eq!(leaders(&idx), ["lib/sub/a.go", "web/service.go"]);
        let all = search(&idx, "Run", 10);
        assert_eq!(all.len(), 5);
        assert!(all.iter().any(|h| h.path == "other/private.go"));
        assert_eq!(search(&idx, "run", 1)[0].path, "other/private.go");
        idx.symbols
            .iter_mut()
            .find(|s| s.file == "lib/sub/c.go")
            .unwrap()
            .doc = "Run the job".into();
        assert_eq!(leaders(&idx), ["lib/sub/c.go", "web/service.go"]);
    }

    #[test]
    fn exact_substring_beats_fuzzy_subsequence() {
        let idx = fixture();
        let hits = search(&idx, "foo", 10);
        assert!(hits.len() >= 2);
        assert_eq!(hits[0].target, "src/foo_helper.rs:1");
        assert!(hits[0].score > hits[1].score);
    }

    #[test]
    fn empty_query_returns_nothing() {
        let idx = fixture();
        assert!(search(&idx, "", 10).is_empty());
    }

    #[test]
    fn case_insensitive() {
        let idx = fixture();
        let lower = search(&idx, "foo", 10);
        let upper = search(&idx, "FOO", 10);
        let mixed = search(&idx, "FoO", 10);
        assert_eq!(lower[0].target, upper[0].target);
        assert_eq!(lower[0].score, upper[0].score);
        assert_eq!(lower[0].score, mixed[0].score);
    }

    #[test]
    fn covers_files_and_symbols_sorted_deterministically() {
        let idx = fixture();
        let hits = search(&idx, "foo", 10);
        let targets: Vec<&str> = hits.iter().map(|h| h.target.as_str()).collect();
        assert!(targets.contains(&"src/foo_helper.rs:1"));
        assert!(targets.contains(&"src/foo_helper.rs"));
        for w in hits.windows(2) {
            assert!(
                w[0].score > w[1].score || (w[0].score == w[1].score && w[0].target < w[1].target)
            );
        }
    }

    #[test]
    fn limit_truncates() {
        let idx = fixture();
        let hits = search(&idx, "o", 1);
        assert_eq!(hits.len(), 1);
    }
}
