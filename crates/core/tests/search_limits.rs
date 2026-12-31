//! Check the pre-batching scoring contract against explicit expected hits.
//! A later directory representative can displace a pending winner, which must
//! remain eligible at its original score even after multiple truncations.
use repowalk_core::model::{FileEntry, Index, Symbol, SymbolKind};
use repowalk_core::search::{search, search_scoped};

fn symbol(path: &str, name: &str, doc: &str) -> Symbol {
    Symbol {
        id: format!("{path}:1"),
        name: name.into(),
        kind: SymbolKind::Function,
        signature: String::new(),
        doc: doc.into(),
        start_line: 1,
        end_line: 1,
        container: None,
        file: path.into(),
    }
}

#[test]
fn late_winner_retains_displaced_declaration_and_file_ties() {
    let mut index = Index::new(".");
    index.symbols.push(symbol("a/early.rs", "Run", ""));
    for i in 0..240 {
        index
            .symbols
            .push(symbol(&format!("a/p{i}.rs"), "runner", ""));
    }
    index.symbols.push(symbol("z/other.rs", "Run", ""));
    index.symbols.push(symbol("a/late.rs", "Run", "Run a task"));
    index.files.push(FileEntry {
        path: "Run".into(),
        lang: "text".into(),
        lines: 1,
        mtime: 0,
        is_entrypoint: false,
    });
    let expected = [
        ("a/late.rs:1", 11.75),
        ("z/other.rs:1", 11.25),
        ("Run", 11.0),
        ("a/early.rs:1", 11.0),
    ];
    for _ in 0..2 {
        for limit in 1..=expected.len() {
            let hits = search(&index, "Run", limit);
            let actual: Vec<_> = hits.iter().map(|h| (h.target.as_str(), h.score)).collect();
            assert_eq!(actual, expected[..limit]);
        }
        let hits = search_scoped(&index, "Run", 1, Some("a/late.rs"));
        assert_eq!((hits[0].line, hits[0].score), (1, 11.5));
        index.symbols.reverse();
    }
}

#[test]
fn case_folding_keeps_the_first_subsequence_and_its_boundary_bonus() {
    let mut index = Index::new(".");
    for name in ["éX", "é_x", "ézzx", "éXtra", "éxx"] {
        index
            .symbols
            .push(symbol(&format!("src/{name}.rs"), name, ""));
    }
    let hits = search(&index, "Éx", usize::MAX);
    let actual: Vec<_> = hits.iter().map(|h| (h.path.as_str(), h.score)).collect();
    assert_eq!(
        actual,
        [
            ("src/éX.rs", 11.5),
            ("src/éXtra.rs", 9.5),
            ("src/éxx.rs", 8.5),
            ("src/é_x.rs", 4.0),
            ("src/ézzx.rs", 3.0),
        ]
    );
}
