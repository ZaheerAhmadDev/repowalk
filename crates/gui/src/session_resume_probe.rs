//! Restart the real shell with eframe storage, including background indexing.
use super::*;
use eframe::App as _;
use egui_kittest::Harness;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Memory(std::collections::HashMap<String, String>);
impl eframe::Storage for Memory {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.into(), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }
    fn flush(&mut self) {}
}

fn launch<'a>(memory: &'a Memory, path: Option<PathBuf>, code: Option<&str>) -> Harness<'a, App> {
    let start = Instant::now();
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280., 800.))
        .build_eframe(|cc| {
            cc.storage = Some(memory);
            App::launch(cc, path, code.map(str::to_owned))
        });
    while h.state().index.is_none() {
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
        assert!(start.elapsed() < Duration::from_secs(30), "index timed out");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    h.step();
    println!("Indexed workspace ready in {:?}", start.elapsed());
    h
}

fn sample() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/sample")
        .canonicalize()
        .unwrap()
}

#[test]
fn restart_preserves_clean_selection_and_explicit_source_wins() {
    let original = Memory::default();
    let mut h = launch(&original, Some(sample()), Some("tool.py:6"));
    let pos = &mut h.state_mut().reader.position;
    assert_eq!(pos.line, 6);
    let anchor = pos.anchor.as_mut().unwrap();
    anchor.range.end = anchor.range.start + "step_one".len();
    let expected = anchor.clone();
    let mut saved = Memory::default();
    h.state_mut().save(&mut saved);
    assert!(saved.0.values().all(|s| !s.contains("Entry shim")));
    let mut reopened = launch(&saved, None, None);
    assert_eq!(
        reopened.state().reader.position.anchor.as_ref(),
        Some(&expected)
    );
    assert_eq!(reopened.state().reader.position.line, 6);
    assert!(reopened.state_mut().workspace.stops().is_empty());
    let requested = launch(&saved, Some(sample()), Some("tool.py:9"));
    assert_eq!(requested.state().reader.position.line, 9);
    drop(requested);
    drop(reopened);
    h.state_mut().dirty_edits.insert("tool.py".into());
    h.state_mut().save(&mut saved);
    let clean = launch(&saved, None, None);
    assert_eq!(clean.state().reader.position.line, 1);
}

#[test]
fn restart_keeps_the_active_diagram() {
    let original = Memory::default();
    let mut h = launch(&original, Some(sample()), None);
    h.state_mut().diagrams.tab = diagrams::DiagramsTab::Modules;
    h.state_mut().set_mode(Mode::Diagrams);
    h.step();
    let mut saved = Memory::default();
    h.state_mut().save(&mut saved);
    let reopened = launch(&saved, None, None);
    assert_eq!(reopened.state().mode, Mode::Diagrams);
    assert_eq!(
        reopened.state().diagrams.tab,
        diagrams::DiagramsTab::Modules
    );
}
