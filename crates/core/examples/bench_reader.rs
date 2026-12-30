//! Reproducible CPU-only source probe. Does not include disk I/O or GUI paint.
use repowalk_core::reader::Document;
use std::{hint::black_box, time::Instant};
fn main() {
    let mut src = String::new();
    for i in 0..4000 {
        src.push_str(&format!("fn f{i}(x: usize) -> usize {{\n    if x > 1 {{\n        return next(x);\n    }}\n    x\n}}\n"));
    }
    let t = Instant::now();
    let d = Document::parse("sample.rs", &src);
    println!(
        "{} source lines · parse {:?}",
        src.lines().count(),
        t.elapsed()
    );
    let mut times = vec![];
    let mut peeks = vec![];
    for i in 0..300 {
        let f = (i * 997) % 4000;
        let t = Instant::now();
        let report = d.report(&src, d.byte(&src, f * 6 + 3, 15));
        assert!(report.call.is_some());
        black_box(report);
        times.push(t.elapsed());
        let t = Instant::now();
        let p = d.parameters(&src, f * 6 + 1, &format!("f{f}")).unwrap();
        assert_eq!(p.len(), 1);
        black_box(p);
        peeks.push(t.elapsed());
    }
    times.sort();
    peeks.sort();
    println!(
        "300 samples · selection p95 {:?} · warm parameter lookup p95 {:?}",
        times[284], peeks[284]
    );
}
