//! Durable, project-local reading lists. Never persist source or model output.
use super::*;
use serde::{Deserialize, Serialize};

mod check;
mod share;
pub(crate) use check::Check;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    pub file: String,
    pub line: usize,
    end: usize,
    byte: usize,
    #[serde(default)]
    until: usize,
    version: u64,
    level: usize,
    pub kind: String,
    note: String,
    revision: Option<String>,
}

impl Mark {
    /// A restart cursor is private to the workspace. Never copy notes or source.
    pub(crate) fn last_read(app: &App) -> Option<Self> {
        let pos = &app.reader.position;
        let anchor = pos.anchor.as_ref()?;
        if app.mode != Mode::Text
            || app.open_file.as_ref() != Some(&anchor.path)
            || app.dirty_edits.contains(&anchor.path)
        {
            return None;
        }
        Some(Self {
            file: anchor.path.clone(),
            line: pos.line,
            end: pos.line,
            byte: anchor.range.start,
            until: anchor.range.end,
            version: anchor.version,
            level: pos.level,
            kind: String::new(),
            note: String::new(),
            revision: None,
        })
    }

    pub fn label(&self) -> String {
        format!("{} · {} L{}–{}", self.kind, self.file, self.line, self.end)
    }
    pub fn open(&self, app: &mut App) {
        if app
            .index
            .as_ref()
            .is_none_or(|idx| !idx.files.iter().any(|f| f.path == self.file))
        {
            app.error = Some("This reading stop no longer exists in the current index".into());
            return;
        }
        app.reader.editing = false;
        app.select(Selection::File(self.file.clone()));
        app.set_mode(Mode::Text);
        app.reader.resume = Some(self.clone());
        app.jump_line = Some(self.line);
    }
    pub(super) fn restore(&self, reader: &mut Reader, d: &Document, src: &str) {
        if self.file == d.path && self.version == d.version && src.is_char_boundary(self.byte) {
            reader.select(d, self.byte, true);
            if self.until > self.byte && src.is_char_boundary(self.until) {
                reader.position.anchor = Some(d.anchor(self.byte..self.until));
            }
            reader.position.level = self.level;
        } else {
            reader.message =
                "This saved range has changed. Review the approximate line before saving it again."
                    .into();
            reader.line(d, src, self.line);
        }
    }
}
fn clean(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            if c.is_control() {
                vec![' ']
            } else if "\\`*_[]<>()!#".contains(c) {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}
fn url_path(path: &str) -> String {
    path.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
pub fn markdown(marks: &[Mark], github: Option<(&str, &str)>) -> String {
    let mut s = String::from("# Reading trail\n\n");
    for m in marks {
        let title = clean(&m.label());
        let link = if let Some(rev) = &m.revision {
            let prefix = github.map_or(String::new(), |(slug, dir)| {
                format!("https://github.com/{slug}/blob/{rev}/{}", url_path(dir))
            });
            format!(
                "[{title}]({prefix}{}#L{}-L{}) · commit `{rev}`",
                url_path(&m.file),
                m.line,
                m.end
            )
        } else {
            format!("{title} · local buffer {:016x}", m.version)
        };
        s.push_str(&format!("- {link}  {}\n", clean(&m.note)));
    }
    s
}

pub(crate) fn list(
    ui: &mut Ui,
    items: &mut Vec<Mark>,
    idx: &Index,
    root: Option<&std::path::Path>,
    check: &mut Check,
    dirty: &std::collections::HashSet<String>,
) -> Option<Mark> {
    let mut open = None;
    let mut remove = None;
    let mut swap = None;
    if items.is_empty() {
        ui.weak("Save a selection from Code to build a reading trail.");
    } else if ui.button("Copy Markdown walkthrough").clicked() {
        let slug = root.and_then(repowalk_core::changes::github_slug);
        let dir = root.and_then(repowalk_core::changes::project_prefix);
        ui.ctx()
            .copy_text(markdown(items, slug.as_deref().zip(dir.as_deref())));
    }
    if let Some(root) = root {
        check.share.show(ui, items, idx, root, dirty);
    }
    check.controls(ui, items, root);
    for (i, m) in items.iter().enumerate() {
        ui.push_id(i, |ui| {
            ui.separator();
            if ui.button(m.label()).clicked() {
                open = Some(m.clone())
            }
            if !idx.files.iter().any(|f| f.path == m.file) {
                ui.colored_label(t::warning(), "Missing from the index");
            }
            check.status(ui, m);
            if dirty.contains(&m.file) {
                ui.weak("Unsaved edits excluded from disk checks");
            }
            if !m.note.is_empty() {
                ui.label(&m.note);
            }
            ui.horizontal(|ui| {
                if i > 0 && ui.small_button("Earlier").clicked() {
                    swap = Some((i, i - 1))
                }
                if i + 1 < items.len() && ui.small_button("Later").clicked() {
                    swap = Some((i, i + 1))
                }
                if ui.small_button("Remove").clicked() {
                    remove = Some(i)
                }
            });
        });
    }
    if let Some(i) = remove {
        items.remove(i);
    } else if let Some((a, b)) = swap {
        items.swap(a, b)
    }
    open
}

impl Reader {
    pub(super) fn trail(
        &mut self,
        ui: &mut Ui,
        d: &Document,
        src: &str,
        app: &App,
        action: &mut Action,
    ) {
        ui.strong("Reading trail");
        ui.weak("Saved locally. Markdown walkthroughs include your notes.");
        ui.add(
            egui::TextEdit::multiline(&mut self.note)
                .char_limit(1600)
                .hint_text("Add a question or note")
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        let range = self.selected();
        ui.horizontal_wrapped(|ui| {
            let kinds = [
                "Come back",
                "Question",
                "Understood",
                "Decision",
                "Explanation",
            ];
            for kind in kinds {
                let needs_text = matches!(kind, "Decision" | "Explanation");
                let enabled = !needs_text || !self.note.trim().is_empty();
                if ui
                    .add_enabled(enabled, egui::Button::new(kind))
                    .on_disabled_hover_text("Write a note above before saving it.")
                    .clicked()
                {
                    let revision = app.atlas.catalog.head.clone().filter(|h| {
                        app.repo.as_ref().is_some_and(|r| {
                            repowalk_core::changes::matches_revision(r, h, &d.path, src)
                        })
                    });
                    *action = Action::Mark(Mark {
                        file: d.path.clone(),
                        line: d.line(range.start),
                        end: d.line(range.end.saturating_sub(1)).max(d.line(range.start)),
                        byte: self.position.anchor.as_ref().unwrap().range.start,
                        until: self.position.anchor.as_ref().unwrap().range.end,
                        level: self.position.level,
                        version: d.version,
                        kind: kind.into(),
                        note: std::mem::take(&mut self.note),
                        revision,
                    });
                }
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_never_restore_obsolete_offsets() {
        let saved = Mark {
            file: "a b.rs".into(),
            line: 3,
            end: 3,
            byte: 9,
            until: 9,
            version: 0,
            level: 3,
            kind: "Question".into(),
            note: "[unsafe](url)".into(),
            revision: Some("deadbee".into()),
        };
        let mut reader = Reader::default();
        saved.restore(&mut reader, &Document::parse("a b.rs", "x"), "x");
        assert_eq!(reader.position.line, 1);
        assert!(!reader.message.is_empty());
        let md = markdown(&[saved], Some(("org/name", "nested dir/")));
        assert!(md.contains("github.com/org/name/blob/deadbee/nested%20dir/"));
        assert!(md.contains("a%20b.rs#L3-L3"));
        assert!(!md.contains("[unsafe](url)"));
    }
}
