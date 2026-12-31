//! Companion to benchmarks/field/desktop.py. Measure real Code frames after
//! indexing, without charging fixture generation or correctness checks to them.
use super::*;
use std::time::Instant;

#[test]
#[ignore = "requires the generated Python project from benchmarks/field/desktop.py"]
fn indexed_code_at_scale() {
    let root = PathBuf::from(std::env::var_os("RW_SCALE_ROOT").expect("run desktop.py"));
    let files: usize = std::env::var("RW_SCALE_FILES").unwrap().parse().unwrap();
    let start = Instant::now();
    let index = repowalk_core::pipeline::build_index(&root, &|_| {}).unwrap();
    let indexing = start.elapsed();
    assert_eq!(index.files.len(), files);
    assert_eq!(index.symbols.len(), files * 100);
    assert!(index.files.iter().all(|file| file.lines == 1000));
    let mut h = harness();
    let app = h.state_mut();
    app.index = Some(Arc::new(index));
    app.repo = Some(root);
    app.show_sidebar = false;
    let mut opens = Vec::new();
    let mut jumps = Vec::new();
    let mut peeks = Vec::new();
    for sample in 0..5 {
        let module = sample * (files - 1) / 4;
        let path = format!("metrics_{module:04}.py");
        let start = Instant::now();
        h.state_mut()
            .goto_file(path.clone(), Some(1), Some(Selection::File(path.clone())));
        h.step();
        opens.push(start.elapsed());
        assert_eq!(h.state().open_file.as_deref(), Some(path.as_str()));
        assert_eq!(h.state().reader.position.line, 1);
        for i in 0..20 {
            let slot = (sample * 12 + i * 17) % 50;
            let line = slot * 20 + 12;
            let start = Instant::now();
            h.state_mut().jump_line = Some(line);
            h.step();
            jumps.push(start.elapsed());
            assert_eq!(h.state().reader.position.line, line);
            // The line jump lands on "total". Select the callee in the
            // assignment before timing the actual accessibility action.
            let text = &h.state().editor_buffers[&path];
            let name = format!("normalize_{module:04}_{slot:02}");
            let anchor = h.state().reader.position.anchor.as_ref().unwrap();
            assert_eq!(anchor.path, path);
            let offset = anchor.range.start;
            assert!(text[offset..].starts_with(&format!("total += {name}(")));
            let at = offset + "total += ".len();
            let definition = text
                .lines()
                .skip(line - 12)
                .take(6)
                .collect::<Vec<_>>()
                .join("\n");
            assert!(definition.starts_with(&format!("def {name}(")));
            h.state_mut().reader.position.anchor.as_mut().unwrap().range = at..at;
            h.step();
            assert!(h.query_by_label(&definition).is_none());
            let start = Instant::now();
            h.get_by_label("Peek").click_accesskit();
            h.step();
            peeks.push(start.elapsed());
            assert!(h.query_by_label(&definition).is_some());
        }
    }
    opens.sort_unstable();
    jumps.sort_unstable();
    peeks.sort_unstable();
    println!(
        "files {files} index {indexing:?} open median {:?} max {:?} jump p95 {:?} peek p95 {:?}",
        opens[2], opens[4], jumps[94], peeks[94]
    );
}
