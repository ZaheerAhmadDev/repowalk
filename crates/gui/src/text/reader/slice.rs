use super::*;
use repowalk_core::reader::slice::{Direction, Slice};
use std::collections::BTreeSet;

pub(super) struct View {
    pub(super) binding: Option<Anchor>,
    anchor: Anchor,
    direction: Direction,
    pub(super) evidence: Slice,
    comparison: Option<[Vec<usize>; 3]>,
    origin: Option<String>,
}

fn label(direction: Direction) -> &'static str {
    match direction {
        Direction::Inputs => "Inputs",
        Direction::Outputs => "Uses",
        Direction::Both => "Both",
    }
}

impl View {
    pub(super) fn at(&self, pos: &Position) -> bool {
        pos.anchor.as_ref() == Some(&self.anchor)
    }

    pub(super) fn matches(&self, doc: &Document) -> bool {
        self.anchor.version == doc.version && self.anchor.path == doc.path
    }

    fn title(&self, doc: &Document, src: &str) -> String {
        let at = self.anchor.range.start;
        let line = doc.line(at);
        let column = src[doc.starts[line - 1]..at].chars().count() + 1;
        format!("{} · L{line}:{column}", label(self.direction))
    }

    fn compare(&self, other: &Slice) -> [Vec<usize>; 3] {
        let lines = |s: &Slice| s.lines.iter().copied().collect::<BTreeSet<_>>();
        let (a, b) = (lines(&self.evidence), lines(other));
        [
            a.difference(&b).copied().collect(),
            a.intersection(&b).copied().collect(),
            b.difference(&a).copied().collect(),
        ]
    }
}

impl Reader {
    pub(super) fn clear_slice(&mut self) {
        if self.slice.take().is_some() {
            self.visible.clear();
            self.reveal = true;
        }
    }

    pub(super) fn follow_argument(
        &mut self,
        doc: &Document,
        jump: ArgumentJump,
    ) -> Option<(String, Direction, Slice)> {
        let target = jump.parameter;
        if doc.path != target.path || doc.version != target.version {
            self.message = "Target changed. Pair the call again before following it.".into();
            return None;
        }
        self.select(doc, target.range.start, true);
        jump.trace
    }

    fn show_slice(&mut self, doc: &Document, src: &str, direction: Direction) {
        let Some(anchor) = &self.position.anchor else {
            return;
        };
        let slice = doc.local_slice(src, anchor.range.start, direction);
        self.apply_slice(direction, slice, None);
    }

    pub(super) fn apply_slice(
        &mut self,
        direction: Direction,
        slice: Slice,
        origin: Option<String>,
    ) {
        let Some(anchor) = &self.position.anchor else {
            return;
        };
        if slice.lines.is_empty() {
            self.message = "No local slice available for this selection.".into();
            return;
        }
        self.visible.clone_from(&slice.lines);
        self.slice = Some(View {
            binding: None,
            anchor: anchor.clone(),
            direction,
            origin,
            comparison: self.baseline.as_ref().map(|first| first.compare(&slice)),
            evidence: slice,
        });
        self.drag_start = None;
        self.reveal = true;
    }

    fn keep_slice(&mut self) {
        self.baseline = self.slice.take();
        self.visible.clear();
        self.reveal = true;
    }

    fn compare_slices(&mut self, ui: &mut Ui, doc: &Document, src: &str) {
        let Some(first) = &self.baseline else { return };
        ui.label(format!("A · {}", first.title(doc, src)));
        if first.evidence.partial {
            ui.colored_label(t::warning(), "A is a partial slice");
        }
        let mut jump = None;
        if ui.small_button("Return to A").clicked() {
            jump = Some(first.anchor.clone());
        }
        if ui.small_button("Clear A").clicked() {
            self.baseline = None;
            return;
        }
        if let Some(second) = &self.slice {
            ui.label(format!("B · {}", second.title(doc, src)));
            ui.weak("Shared lines may contain different expressions.");
            let Some(groups) = &second.comparison else {
                return;
            };
            for (name, lines) in ["A only", "Shared", "B only"].into_iter().zip(groups) {
                ui.collapsing(format!("{name} · {}", lines.len()), |ui| {
                    for &line in lines {
                        let row = doc.row(src, line);
                        let text = src[row.clone()].trim().chars().take(72).collect::<String>();
                        if ui.link(format!("L{line}  {text}")).clicked() {
                            jump = Some(doc.anchor(row.start..row.start));
                        }
                    }
                });
            }
        } else {
            ui.weak("Select another identifier and choose a slice for B.");
        }
        if let Some(anchor) = jump {
            self.clear_slice();
            self.select(doc, anchor.range.start, true);
            self.position.anchor = Some(anchor);
        }
    }

    pub(super) fn slice_controls(&mut self, ui: &mut Ui, doc: &Document, src: &str) {
        if self.report.scope.is_some() && !self.report.uses.is_empty() && self.position.level == 0 {
            t::section_header(ui, "Local slice");
            ui.horizontal_wrapped(|ui| {
                for direction in [Direction::Inputs, Direction::Outputs, Direction::Both] {
                    if ui.button(label(direction)).clicked() {
                        self.show_slice(doc, src, direction);
                    }
                }
            });
            if let Some(slice) = &self.slice {
                if let Some(origin) = &slice.origin {
                    ui.label(origin);
                    ui.weak("Static argument mapping. Use Back to return to the call.");
                }
                ui.weak("Possible local assignments in source order. ? marks a guard. Aliases, calls and loop iterations may hide other paths.");
                if slice.evidence.partial {
                    ui.colored_label(t::warning(), "Partial slice · syntax or analysis limit");
                }
                if self.baseline.is_none() && ui.button("Keep as A for comparison").clicked() {
                    self.keep_slice();
                }
            }
        }
        self.compare_slices(ui, doc, src);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_callee_cannot_reuse_parameter_offsets_or_slices() {
        let src = "fn pay(amount: usize) { send(amount); }";
        let doc = Document::parse("pay.rs", src);
        let at = src.find("amount").unwrap();
        let jump = ArgumentJump {
            binding: None,
            parameter: doc.anchor(at..at + 6),
            trace: Some((
                "checkout".into(),
                Direction::Outputs,
                doc.local_slice(src, at, Direction::Outputs),
            )),
        };
        let changed = Document::parse("pay.rs", "fn pay() {}");
        let mut reader = Reader::default();
        assert!(reader.follow_argument(&changed, jump).is_none());
        assert!(reader.position.anchor.is_none());
        assert!(reader.message.contains("Target changed"));
    }

    #[test]
    fn slice_navigation_restores_rows_and_keeps_existing_folds() {
        let src = "function f(x) {\n  const y = x;\n  log(y);\n  other();\n}";
        let doc = Document::parse("a.js", src);
        let mut reader = Reader::default();
        reader.position.pane = Pane::Values;
        reader.position.folded.push(4..5);
        reader.select(&doc, src.find("y =").unwrap(), false);
        reader.prepare(&doc, src);
        reader.show_slice(&doc, src, Direction::Both);
        reader.prepare_rows(&doc);
        assert_eq!(reader.visible, [1, 2, 3]);
        reader.line(&doc, src, 3);
        reader.prepare(&doc, src);
        reader.prepare_rows(&doc);
        assert!(reader.slice.is_none());
        assert_eq!(reader.visible, [1, 2, 3, 5]);
    }

    #[test]
    fn comparison_preserves_anchor_until_file_or_version_changes() {
        let src = "def f(x):\n    a = x + 1\n    b = x * 2\n    return a + b";
        let doc = Document::parse("a.py", src);
        for (file, text) in [("b.py", src), ("a.py", "def f(x): return x")] {
            let other = Document::parse(file, text);
            let mut reader = Reader::default();
            reader.position.pane = Pane::Values;
            let a = src.find("a =").unwrap();
            reader.select(&doc, a, false);
            reader.prepare(&doc, src);
            reader.show_slice(&doc, src, Direction::Inputs);
            reader.keep_slice();
            reader.prepare_rows(&doc);
            assert_eq!(reader.visible, [1, 2, 3, 4]);
            reader.select(&doc, src.find("b =").unwrap(), true);
            reader.prepare(&doc, src);
            reader.show_slice(&doc, src, Direction::Inputs);
            let first = reader.baseline.as_ref().unwrap();
            assert_eq!(first.anchor.range.start, a);
            assert_eq!(
                *reader.slice.as_ref().unwrap().comparison.as_ref().unwrap(),
                [vec![2], vec![1], vec![3]]
            );
            reader.select(&other, 0, true);
            reader.prepare(&other, text);
            assert!(reader.baseline.is_none() && reader.slice.is_none());
        }
    }
}
