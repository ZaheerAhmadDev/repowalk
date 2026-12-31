//! Measure resident-index search separately from CLI startup and index loading.
use repowalk_core::model::{FileEntry, Index, Symbol, SymbolKind};
use repowalk_core::search::search_scoped;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut index = Index::new("/synthetic");
    for file in 0..5000 {
        let path = format!("src/group_{:03}/unit_{file:04}.rs", file / 50);
        index.files.push(FileEntry {
            path: path.clone(),
            lang: "rust".into(),
            lines: 1000,
            mtime: 0,
            is_entrypoint: false,
        });
        for slot in 0..100 {
            let line = slot * 10 + 1;
            index.symbols.push(Symbol {
                id: format!("{path}:{line}"),
                name: if slot == 0 {
                    "normalize".into()
                } else {
                    format!("normalize_{file:04}_{slot:02}")
                },
                kind: SymbolKind::Function,
                signature: String::new(),
                doc: String::new(),
                start_line: line,
                end_line: line + 9,
                container: None,
                file: path.clone(),
            });
        }
    }
    let last = index.files.last().unwrap().path.as_str();
    for (query, scope, expected) in [
        ("n", None, 20),
        ("normalize", None, 20),
        ("normalize_4999_99", None, 1),
        ("normalize", Some(last), 20),
        ("absent", None, 0),
    ] {
        let baseline = search_scoped(&index, query, 20, scope);
        assert_eq!(baseline.len(), expected);
        if query == "normalize_4999_99" {
            assert_eq!(baseline[0].target, format!("{last}:991"));
        }
        if scope.is_some() {
            assert_eq!(baseline[0].target, format!("{last}:1"));
        }
        let mut samples = Vec::new();
        for _ in 0..21 {
            let start = Instant::now();
            let hits = search_scoped(black_box(&index), query, 20, scope);
            samples.push(start.elapsed().as_micros());
            assert_eq!(hits.len(), baseline.len());
            for (a, b) in hits.iter().zip(&baseline) {
                assert_eq!(a.target, b.target);
                assert_eq!(a.score, b.score);
            }
        }
        samples.sort_unstable();
        let row = serde_json::json!({
            "symbols": index.symbols.len(),
            "files": index.files.len(),
            "query": query,
            "scope": scope,
            "median_us": samples[10],
            "p95_us": samples[19],
            "times_us": samples,
            "hits": baseline,
        });
        println!("SEARCH {row}");
    }
}
