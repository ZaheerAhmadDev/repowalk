//! Review every file once. Group by top-level folder with a final test pass.
use super::{Comparison, Ui};
use eframe::egui::{self, ScrollArea};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Tour {
    groups: Vec<(String, Vec<usize>)>,
    active: Option<usize>,
}

impl Tour {
    pub fn build(c: &Comparison) -> Self {
        let mut groups = BTreeMap::new();
        for (i, change) in c.changes.iter().enumerate() {
            let key = if repowalk_core::walk::test_path(&change.path) {
                (2, "Possible tests")
            } else if let Some((folder, _)) = change.path.split_once('/') {
                (1, folder)
            } else {
                (0, "Project root")
            };
            groups.entry(key).or_insert_with(Vec::new).push(i);
        }
        Self {
            groups: groups
                .into_iter()
                .map(|((kind, name), items)| {
                    (
                        if kind == 1 {
                            format!("{name}/")
                        } else {
                            name.to_owned()
                        },
                        items,
                    )
                })
                .collect(),
            active: None,
        }
    }
    pub fn clear(&mut self) {
        self.active = None;
    }
    pub fn rows(&self) -> Option<&[usize]> {
        self.active.map(|i| self.groups[i].1.as_slice())
    }
    pub fn controls(&mut self, ui: &mut Ui) -> bool {
        let old = self.active;
        match self.active {
            None => {
                if ui
                    .button(format!("Review tour · {} groups", self.groups.len()))
                    .clicked()
                {
                    self.active = Some(0);
                }
            }
            Some(mut i) => {
                let count = self.groups.len();
                if ui
                    .add_enabled(i > 0, egui::Button::new("Previous group"))
                    .clicked()
                {
                    i -= 1;
                }
                egui::ComboBox::from_id_salt("review-groups")
                    .selected_text(format!(
                        "{}/{}   {}   ({})",
                        i + 1,
                        count,
                        self.groups[i].0,
                        self.groups[i].1.len()
                    ))
                    .show_ui(ui, |ui| {
                        ScrollArea::vertical().max_height(220.).show_rows(
                            ui,
                            super::t::row_height(),
                            count,
                            |ui, range| {
                                for j in range {
                                    let (name, rows) = &self.groups[j];
                                    ui.selectable_value(
                                        &mut i,
                                        j,
                                        format!("{name}   ({})", rows.len()),
                                    );
                                }
                            },
                        );
                    });
                if ui
                    .add_enabled(i + 1 < count, egui::Button::new("Next group"))
                    .clicked()
                {
                    i += 1;
                }
                self.active = if ui.button("End tour").clicked() {
                    None
                } else {
                    Some(i)
                };
            }
        }
        self.active != old
    }
}
pub fn question(path: &str, status: char) -> &'static str {
    if repowalk_core::walk::test_path(path) {
        "Which behavior does this test check? Use the comparison paths to verify its association. Execution is unknown."
    } else {
        match status{
            'A'|'?'=>"What calls this new file? Check its entry points and dependencies in the architecture comparison.",
            'D'=>"Which callers relied on the deleted file? Check removed links and lost callers.",
            'R'=>"Do callers use the new path? Check old and new imports.",
            _=>"Which definitions changed? Compare their callers, check for duplicates and follow the affected entry points.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::changes::{Change, Target};
    #[test]
    fn covers_each_file_once_with_tests_last() {
        let c = Comparison {
            base: String::new(),
            head: None,
            target: Target::Worktree,
            changes: [
                "a/b.py",
                "a/test_flow.py",
                "entry.py",
                "b/main.rs",
                "a/b2.py",
            ]
            .into_iter()
            .map(|path| Change {
                path: path.into(),
                status: 'M',
                previous: None,
            })
            .collect(),
        };
        let t = Tour::build(&c);
        assert_eq!(t.groups.len(), 4);
        assert_eq!(
            t.groups
                .iter()
                .flat_map(|(_, g)| g.iter().copied())
                .collect::<Vec<_>>(),
            [2, 0, 4, 3, 1]
        );
    }
}
