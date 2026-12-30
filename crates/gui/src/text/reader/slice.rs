use super::*;
use repowalk_core::reader::slice::Direction;

impl Reader {
    pub(super) fn clear_slice(&mut self) {
        if self.slice.take().is_some() {
            self.visible.clear();
            self.reveal = true;
        }
    }

    fn show_slice(&mut self, doc: &Document, src: &str, direction: Direction) {
        let Some(anchor) = &self.position.anchor else {
            return;
        };
        let slice = doc.local_slice(src, anchor.range.start, direction);
        if slice.lines.is_empty() {
            return;
        }
        self.visible.clone_from(&slice.lines);
        self.slice = Some(slice);
        self.drag_start = None;
        self.reveal = true;
    }

    pub(super) fn slice_controls(&mut self, ui: &mut Ui, doc: &Document, src: &str) {
        if self.report.scope.is_none()
            || self.report.uses.is_empty()
            || self.position.level != 0
        {
            return;
        }
        t::section_header(ui, "Local slice");
        ui.horizontal_wrapped(|ui| {
            for (name, direction) in [
                ("Inputs", Direction::Inputs),
                ("Uses", Direction::Outputs),
                ("Both", Direction::Both),
            ] {
                if ui.button(name).clicked() {
                    self.show_slice(doc, src, direction);
                }
            }
        });
        if let Some(slice) = &self.slice {
            ui.weak("Possible local assignments in source order. ? marks a guard. Aliases, calls and loop iterations may hide other paths.");
            if slice.partial {
                ui.colored_label(t::warning(), "Partial slice · syntax or analysis limit");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
