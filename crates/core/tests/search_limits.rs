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

#[test]
fn path_bonus_follows_each_file_and_documentation_stays_per_symbol() {
    let mut index = Index::new(".");
    // Vary case to exercise the prefix shortcut without the directory bonus.
    for (line, (path, doc)) in [
        ("src/RUN.rs", ""),
        ("src/RUN.rs", "run"),
        ("src/other.rs", ""),
        ("src/other.rs", "run"),
        ("src/RUN.rs", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let mut item = symbol(path, "runner", doc);
        item.start_line = line + 1;
        item.end_line = line + 1;
        item.id = format!("{path}:{}", line + 1);
        index.symbols.push(item);
    }
    let hits = search(&index, "Run", 5);
    assert_eq!(
        hits.iter().map(|h| (h.line, h.score)).collect::<Vec<_>>(),
        [(2, 10.0), (1, 9.5), (5, 9.5), (4, 9.5), (3, 9.0)]
    );
    // The one-byte case still earns both path and documentation bonuses.
    let first = search(&index, "R", 1);
    assert_eq!((first[0].line, first[0].score), (2, 8.0));
    // A non-prefix subsequence can still contain a later full substring.
    index.symbols = vec![symbol("src/other.rs", "r_run", "")];
    assert_eq!(search(&index, "Run", 1)[0].score, 8.0);
}
