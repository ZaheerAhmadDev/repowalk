//! Portable anchors omit notes, reading status, source and revision claims.
use super::{egui, Index, Mark, Ui};
use repowalk_core::reader::version;
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

const HEADER: &str = "RepoWalk trail v1";
const LIMIT: usize = 32768;

fn relative(file: &str) -> bool {
    !file.is_empty()
        && !file.chars().any(char::is_control)
        && !file.contains([':', '\\'])
        && file.split('/').all(|s| !matches!(s, "" | "." | ".."))
}

fn export(items: &[Mark]) -> Option<String> {
    if !(1..=32).contains(&items.len()) {
        return None;
    }
    let mut text = format!("{HEADER}\n");
    for m in items {
        if !relative(&m.file) {
            return None;
        }
        text.push_str(&format!(
            "{:016x}\t{}\t{}\t{}\n",
            m.version,
            m.byte,
            m.until.max(m.byte),
            m.file
        ));
    }
    (text.len() <= LIMIT).then_some(text)
}

fn parse(text: &str) -> Option<Vec<Mark>> {
    let mut lines = text.lines();
    if text.len() > LIMIT || lines.next()? != HEADER {
        return None;
    }
    let mut stops = Vec::new();
    for row in lines {
        let mut fields = row.splitn(4, '\t');
        let version = u64::from_str_radix(fields.next()?, 16).ok()?;
        let byte = fields.next()?.parse().ok()?;
        let until = fields.next()?.parse().ok()?;
        let file = fields.next()?;
        if stops.len() >= 32 || until < byte || !relative(file) {
            return None;
        }
        stops.push(Mark {
            file: file.into(),
            byte,
            until,
            version,
            level: 0,
            line: 0,
            end: 0,
            kind: "Come back".into(),
            note: String::new(),
            revision: None,
        });
    }
    (!stops.is_empty()).then_some(stops)
}

fn validate(root: &Path, mut stops: Vec<Mark>) -> Option<Vec<Mark>> {
    let root = root.canonicalize().ok()?;
    let mut remaining: u64 = 8 << 20;
    let mut files = std::collections::BTreeMap::new();
    for stop in &mut stops {
        let src = match files.entry(stop.file.clone()) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let path = root.join(&stop.file).canonicalize().ok()?;
                if !path.starts_with(&root) || !path.is_file() {
                    return None;
                }
                let mut src = String::new();
                let limit = remaining.min(2 << 20);
                let mut input = std::fs::File::open(path).ok()?.take(limit + 1);
                input.read_to_string(&mut src).ok()?;
                if src.len() as u64 > limit {
                    return None;
                }
                remaining -= src.len() as u64;
                e.insert(src)
            }
        };
        if version(src) != stop.version
            || !src.is_char_boundary(stop.byte)
            || !src.is_char_boundary(stop.until)
        {
            return None;
        }
        let line = |n| 1 + src.as_bytes()[..n].iter().filter(|&&b| b == b'\n').count();
        stop.line = line(stop.byte);
        stop.end = line(stop.until.saturating_sub(1)).max(stop.line);
    }
    Some(stops)
}

#[derive(Default)]
pub(super) struct Share {
    text: String,
    message: String,
    pending: Option<Receiver<Option<Vec<Mark>>>>,
}

impl Share {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        items: &mut Vec<Mark>,
        idx: &Index,
        root: &Path,
        dirty: &HashSet<String>,
    ) {
        let available = |m: &Mark| {
            let saved = !dirty.contains(&m.file);
            saved && idx.files.iter().any(|f| f.path == m.file)
        };
        ui.collapsing("Share reading locations", |ui| {
            ui.weak("Includes relative paths, buffer stamps and offsets. Excludes source, notes and status. Review paths before sharing.");
            if let Some(rx) = &self.pending {
                match rx.try_recv() {
                    Err(TryRecvError::Empty) => {
                        ui.spinner();
                        return;
                    }
                    Ok(Some(stops)) if stops.iter().all(available) => {
                        self.message = format!("Added {} stops to revisit.", stops.len());
                        items.extend(stops);
                        self.text.clear();
                    }
                    _ => self.message = "Nothing added. Check file versions and ranges.".into(),
                }
                self.pending = None;
            }
            if ui.button("Prepare locations").clicked() {
                if let Some(text) = export(items) {
                    self.text = text;
                    self.message.clear();
                } else {
                    self.text.clear();
                    self.message = "Use 1–32 stops with portable paths, up to 32 KiB.".into();
                }
            }
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .char_limit(LIMIT)
                    .hint_text("Paste a RepoWalk trail or prepare one above"),
            );
            if ui.button("Copy locations").clicked() {
                if let Some(text) = parse(&self.text).and_then(|stops| export(&stops)) {
                    ui.ctx().copy_text(text);
                    self.message = "Copied locations.".into();
                } else {
                    self.message = "Invalid trail. Nothing copied.".into();
                }
            }
            if ui.button("Validate and append").clicked() {
                let Some(stops) = parse(&self.text).filter(|v| v.iter().all(available)) else {
                    self.message = "Check the format, index and unsaved changes.".into();
                    return;
                };
                let (tx, rx) = mpsc::channel();
                self.pending = Some(rx);
                let root = root.to_owned();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ = tx.send(validate(&root, stops));
                    ctx.request_repaint();
                });
            }
            ui.label(&self.message);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_metadata_and_rejects_unsafe_or_excess_rows() {
        let row = "0000000000000001\t0\t1\tsrc/a b.rs\n";
        let input = format!("{HEADER}\n{row}");
        let mut marks = parse(&input).unwrap();
        marks[0].note = "private".into();
        marks[0].revision = Some("secret".into());
        marks[0].kind = "Question".into();
        assert_eq!(export(&marks).unwrap(), input);
        for path in ["../a", "a/../b", "/a", "a\\b", "C:/a", "a\tb"] {
            assert!(parse(&input.replace("src/a b.rs", path)).is_none());
        }
        assert!(parse(&format!("{HEADER}\n{}", row.repeat(33))).is_none());
        assert!(parse(&input.replace("\t0\t1", "\t2\t1")).is_none());
    }

    #[test]
    fn native_clipboard_fixture_matches_notebook_export() {
        // Shared wire example with benchmarks/clipboard/roundtrip.cjs.
        let source = "😀 price + price";
        let expected = "RepoWalk trail v1\n\
            c3e11960f0f3aa41\t13\t18\tsrc/café 价格.py\n\
            c3e11960f0f3aa41\t5\t10\tsrc/café 价格.py\n";
        let mut marks = parse(&expected.replace('\n', "\r\n")).unwrap();
        assert_eq!(marks.len(), 2);
        assert_eq!((marks[0].byte, marks[1].byte), (13, 5));
        for mark in &mut marks {
            assert_eq!(mark.version, version(source));
            assert_eq!(&source[mark.byte..mark.until], "price");
            mark.note = "not for sharing".into();
            mark.revision = Some("private".into());
        }
        assert_eq!(export(&marks).as_deref(), Some(expected));
    }

    #[test]
    fn checks_all_anchors_before_append_and_preserves_order() {
        let root = std::env::temp_dir().join(format!("rw-share-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("a.rs");
        let src = "π\nabc";
        std::fs::write(&path, src).unwrap();
        let v = version(src);
        let text = format!("{HEADER}\n{v:x}\t3\t6\ta.rs\n{v:x}\t0\t2\ta.rs");
        let marks = parse(&text).unwrap();
        let checked = validate(&root, marks.clone()).unwrap();
        assert_eq!((checked[0].line, checked[1].line), (2, 1));
        assert_eq!(checked[0].kind, "Come back");
        let mut invalid = marks.clone();
        invalid[1].byte = 1;
        assert!(validate(&root, invalid).is_none());
        std::fs::write(&path, "edited").unwrap();
        assert!(validate(&root, marks).is_none());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
