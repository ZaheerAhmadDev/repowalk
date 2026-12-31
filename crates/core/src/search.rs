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
    // Score the first subsequence in one pass without allocating character
    // and position vectors for every symbol and file.
    let mut chars = query.chars();
    let mut next = chars.next();
    let mut previous: Option<char> = None;
    let mut consecutive = false;
    for c in name.chars() {
        let Some(wanted) = next else { break };
        let matched = if c.is_ascii() && wanted.is_ascii() {
            c.eq_ignore_ascii_case(&wanted)
        } else {
            c.to_lowercase().eq(wanted.to_lowercase())
        };
        if matched {
            if consecutive {
                score += 1.0;
            }
            if previous.is_none_or(|prev| {
                matches!(prev, '_' | '-' | '/' | '.' | ' ')
                    || (prev.is_lowercase() && c.is_uppercase())
            }) {
                score += 1.0;
            }
            next = chars.next();
        }
        consecutive = matched;
        previous = Some(c);
    }
    next.is_none().then_some(score + 2.0)
}

struct Candidate<'a> {
    target: &'a str,
    path: &'a str,
    line: usize,
    score: f64,
    order: usize,
}

fn ranked(a: &Candidate<'_>, b: &Candidate<'_>) -> std::cmp::Ordering {
    b.score
        .total_cmp(&a.score)
        .then_with(|| a.target.cmp(b.target))
        .then_with(|| a.order.cmp(&b.order))
}

fn symbol_score(sym: &Symbol, query: &str, query_lower: &str) -> Option<f64> {
    let mut score = score_name(&sym.name, query, query_lower)?;
    if !sym.doc.is_empty() && sym.doc.to_lowercase().contains(query_lower) {
        score += 0.5;
    }
    if sym.file.to_lowercase().contains(query_lower) {
        score += 0.5;
    }
    Some(score)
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
    // Only the best limit entries from each batch can reach the final list.
    // The traversal ordinal preserves stable ties even across partitions.
    let batch = limit.saturating_mul(2).max(64);
    let mut hits = Vec::new();
    let mut push = |candidate| {
        hits.push(candidate);
        if hits.len() == batch {
            hits.select_nth_unstable_by(limit, ranked);
            hits.truncate(limit);
        }
    };
    let mut representatives = std::collections::BTreeMap::new();
    for (order, sym) in idx.symbols.iter().enumerate() {
        if file.is_some_and(|path| path != sym.file) {
            continue;
        }
        if let Some(score) = symbol_score(sym, query, &query_lower) {
            let mut hit = Candidate {
                target: &sym.id,
                path: &sym.file,
                line: sym.start_line,
                score,
                order,
            };
            // Defer just the current winner for each directory. A displaced
            // winner still competes for a normal place in the result set.
            if file.is_none() && sym.name == query {
                let directory = sym.file.rsplit_once('/').map_or("", |(dir, _)| dir);
                match representatives.entry(directory) {
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        entry.insert(hit);
                        continue;
                    }
                    std::collections::btree_map::Entry::Occupied(mut entry) => {
                        if ranked(&hit, entry.get()).is_lt() {
                            hit = entry.insert(hit);
                        }
                    }
                }
            }
            push(hit);
        }
    }
    if file.is_none() {
        for mut best in representatives.into_values() {
            best.score += 0.25;
            push(best);
        }
        for (i, file) in idx.files.iter().enumerate() {
            if let Some(score) = score_name(&file.path, query, &query_lower) {
                push(Candidate {
                    target: &file.path,
                    path: &file.path,
                    line: 0,
                    score,
                    order: idx.symbols.len() + i,
                });
            }
        }
    }
    hits.sort_unstable_by(ranked);
    hits.into_iter()
        .take(limit)
        .map(|hit| Hit {
            target: hit.target.into(),
            path: hit.path.into(),
            line: hit.line,
            score: hit.score,
        })
        .collect()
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

    #[test]
    fn bounded_results_preserve_full_sort_and_stable_ties() {
        let mut idx = fixture();
        for i in (1..=401).rev() {
            let mut sym = idx.symbols[0].clone();
            sym.name = ["foo", "FooBar", "f_o_o", "éFoo"][i % 4].into();
            sym.id = format!("same:{}", i % 13);
            sym.start_line = i;
            idx.symbols.push(sym);
        }
        for scope in [None, Some("src/foo_helper.rs")] {
            for query in ["f", "fo", "foo", "É", "fb", "no_matches"] {
                let all = search_scoped(&idx, query, usize::MAX, scope);
                for limit in [0, 1, 20, 32, 63, 100, 401] {
                    let hits = search_scoped(&idx, query, limit, scope);
                    assert_eq!(hits.len(), limit.min(all.len()));
                    for (hit, expected) in hits.iter().zip(&all) {
                        assert_eq!(hit.target, expected.target);
                        assert_eq!(hit.line, expected.line);
                        assert_eq!(hit.score, expected.score);
                    }
                }
            }
        }
        let hits = search(&idx, "foo", 20);
        for pair in hits.windows(2) {
            if pair[0].target == pair[1].target && pair[0].score == pair[1].score {
                assert!(pair[0].line > pair[1].line);
            }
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
