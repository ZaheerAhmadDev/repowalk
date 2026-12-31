//! Compare lookup on an identical already-loaded analysis. See README.md.
#![allow(dead_code)]
use analysis::*;
use repowalk_core::analysis;
mod baseline;
mod candidate;

fn main() {
    let mut a = Analysis::new();
    for i in 0..250_000 {
        let id = format!("src/file.py:{i}");
        a.cfgs.push(FunctionCfg {
            symbol: id.clone(),
            nodes: vec![],
            edges: vec![],
            cyclomatic: 1,
            max_nesting: 0,
            cognitive: 0,
        });
        a.uses.push(UseSite {
            target: id,
            file: "src/main.py".into(),
            line: i,
            col: 3,
            kind: UseKind::Call,
            snippet: String::new(),
        });
    }
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let before = baseline::references_for_symbol(&a, "src/file.py:65535", "run");
        let elapsed = t.elapsed();
        let now = std::time::Instant::now();
        let after = candidate::references_for_symbol(&a, "src/file.py:65535", "run");
        println!("old {elapsed:?} new {:?}", now.elapsed());
        assert_eq!(before.resolved, after.resolved);
        assert_eq!(before.by_name, after.by_name);
        assert_eq!(after.len(), 1);
    }
}
