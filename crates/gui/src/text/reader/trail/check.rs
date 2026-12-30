//! A user-requested snapshot. Retain only version stamps, never source.
use super::{t, Mark, Ui};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Disk {
    Version(u64),
    Missing,
    Unknown,
}

fn inspect(root: &Path, file: &str) -> Disk {
    const LIMIT: u64 = 2 << 20;
    let path = Path::new(file);
    use std::path::Component;
    let local = |c| matches!(c, Component::Normal(_) | Component::CurDir);
    if !path.components().all(local) {
        return Disk::Unknown;
    }
    let path = match root.join(path).canonicalize() {
        Ok(path) if path.starts_with(root) && path.is_file() => path,
        Err(e) if e.kind() == ErrorKind::NotFound => return Disk::Missing,
        _ => return Disk::Unknown,
    };
    let mut text = String::new();
    let Ok(input) = std::fs::File::open(path) else {
        return Disk::Unknown;
    };
    match input.take(LIMIT + 1).read_to_string(&mut text) {
        Ok(n) if n as u64 <= LIMIT => Disk::Version(repowalk_core::reader::version(&text)),
        _ => Disk::Unknown,
    }
}

type Snapshot = BTreeMap<String, Disk>;

#[derive(Default)]
pub(crate) struct Check {
    pub(super) share: super::share::Share,
    pending: Option<Receiver<Snapshot>>,
    snapshot: Option<Snapshot>,
    failed: bool,
}

fn needs_review(mark: &Mark, snapshot: &Snapshot) -> bool {
    matches!(mark.kind.as_str(), "Decision" | "Explanation")
        && match snapshot.get(&mark.file) {
            Some(Disk::Version(v)) => *v != mark.version,
            Some(Disk::Missing) => true,
            _ => false,
        }
}

impl Check {
    pub(super) fn controls(&mut self, ui: &mut Ui, items: &[Mark], root: Option<&Path>) {
        if items.is_empty() {
            self.pending = None;
            self.snapshot = None;
            self.failed = false;
            return;
        }
        let count = |kind: &str| items.iter().filter(|m| m.kind == kind).count();
        ui.label(format!(
            "{} understood · {} questions · {} to revisit",
            count("Understood"),
            count("Question"),
            count("Come back")
        ));
        if count("Decision") + count("Explanation") > 0 {
            ui.label(format!(
                "{} decisions · {} explanations",
                count("Decision"),
                count("Explanation")
            ));
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(snapshot) => self.snapshot = Some(snapshot),
                Err(TryRecvError::Disconnected) => self.failed = true,
                Err(TryRecvError::Empty) => {
                    ui.spinner();
                    ui.weak("Checking saved files…");
                    return;
                }
            }
            self.pending = None;
        }
        if let Some(root) = root {
            if ui.button("Check saved files on disk").clicked() {
                let paths: BTreeSet<_> = items.iter().map(|m| m.file.clone()).collect();
                let root = root.to_owned();
                let ctx = ui.ctx().clone();
                let (tx, rx) = mpsc::channel();
                self.pending = Some(rx);
                self.failed = false;
                self.snapshot = None;
                std::thread::spawn(move || {
                    let mut results = Snapshot::new();
                    if let Ok(root) = root.canonicalize() {
                        for path in paths.into_iter().take(128) {
                            let status = inspect(&root, &path);
                            results.insert(path, status);
                        }
                    }
                    let _ = tx.send(results);
                    ctx.request_repaint();
                });
            }
        }
        if self.failed {
            ui.weak("Check interrupted. Try again.");
        }
        if let Some(snapshot) = &self.snapshot {
            let review = items.iter().filter(|m| needs_review(m, snapshot)).count();
            if review > 0 {
                ui.colored_label(
                    t::warning(),
                    format!("Review {review} notes with changed or missing source"),
                );
            }
            let changed = items
                .iter()
                .filter(
                    |m| matches!(snapshot.get(&m.file), Some(Disk::Version(v)) if *v != m.version),
                )
                .count();
            ui.weak(format!(
                "Last disk check · {changed} stops in changed files"
            ));
        }
    }

    pub(super) fn status(&self, ui: &mut Ui, mark: &Mark) {
        if let Some(snapshot) = &self.snapshot {
            if needs_review(mark, snapshot) {
                ui.colored_label(
                    t::warning(),
                    "Recheck this note against the current source.",
                );
            }
            match snapshot.get(&mark.file) {
                Some(Disk::Version(v)) if *v == mark.version => {
                    ui.weak("File matched at last check");
                }
                Some(Disk::Version(_)) => {
                    ui.colored_label(t::warning(), "File changed · review this stop");
                }
                Some(Disk::Missing) => {
                    ui.colored_label(t::warning(), "Missing on disk at last check");
                }
                _ => {
                    ui.weak("Not checked · unavailable or outside the scan limits");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn flags_changed_and_missing_evidence_only_for_reasoning_notes() {
        let mut mark = Mark {
            file: "a.py".into(),
            line: 1,
            end: 1,
            byte: 0,
            until: 1,
            version: 7,
            level: 0,
            kind: "Decision".into(),
            note: "Keep this fallback for offline mode".into(),
            revision: None,
        };
        let mut snapshot = Snapshot::new();
        for kind in ["Decision", "Explanation"] {
            mark.kind = kind.into();
            for (disk, expected) in [
                (Disk::Version(7), false),
                (Disk::Version(8), true),
                (Disk::Unknown, false),
                (Disk::Missing, true),
            ] {
                snapshot.insert(mark.file.clone(), disk);
                assert_eq!(needs_review(&mark, &snapshot), expected);
            }
        }
        mark.kind = "Question".into();
        assert!(!needs_review(&mark, &snapshot));
    }

    #[test]
    fn distinguishes_changed_missing_and_unreadable_without_touching_sources() {
        let dir = std::env::temp_dir().join(format!("repowalk-notes-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let root = dir.canonicalize().unwrap();
        let path = root.join("a.py");
        fs::write(&path, "x = 1").unwrap();
        let saved = Disk::Version(repowalk_core::reader::version("x = 1"));
        assert_eq!(inspect(&root, "a.py"), saved);
        fs::write(&path, "x = 2").unwrap();
        assert_ne!(inspect(&root, "a.py"), saved);
        assert_eq!(fs::read_to_string(&path).unwrap(), "x = 2");
        fs::write(&path, [255]).unwrap();
        assert_eq!(inspect(&root, "a.py"), Disk::Unknown);
        fs::remove_file(path).unwrap();
        assert_eq!(inspect(&root, "a.py"), Disk::Missing);
        assert_eq!(inspect(&root, "../outside.py"), Disk::Unknown);
        fs::remove_dir_all(dir).unwrap();
    }
}
