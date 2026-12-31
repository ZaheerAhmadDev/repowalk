//! Compare exact rank, score and position against the old ranker.
#![allow(dead_code)]
use model::{Index, Symbol, SymbolKind};
use repowalk_core::model;
mod baseline;
mod candidate;
fn main() {
    let mut idx = Index::new(".");
    for i in 0..250_000 {
        idx.symbols.push(Symbol {
            id: format!("src/api.rs:{i}"),
            file: "src/api.rs".into(),
            name: match i % 4 {
                0 => format!("read_item_{i}"),
                1 => format!("readItem{i}"),
                2 => format!("Écrire{i}"),
                _ => "run".into(),
            },
            kind: SymbolKind::Function,
            signature: String::new(),
            start_line: i,
            end_line: i + 1,
            container: None,
            doc: if i % 10 == 0 {
                "Read item".into()
            } else {
                String::new()
            },
        });
    }
    for q in ["r", "read", "run", "ri", "iT", "_", "It_", "écr", "missing"] {
        let now = std::time::Instant::now();
        let before = baseline::search(&idx, q, 20);
        let elapsed = now.elapsed();
        let now = std::time::Instant::now();
        let after = candidate::search(&idx, q, 20);
        println!("{q} old {elapsed:?} new {:?}", now.elapsed());
        assert_eq!(before.len(), after.len());
        for (x, y) in before.iter().zip(&after) {
            assert_eq!(
                (&x.target, &x.path, x.line, x.score),
                (&y.target, &y.path, y.line, y.score)
            );
        }
    }
}
