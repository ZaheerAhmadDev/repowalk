//! Source questions reuse the existing editable, explicit-send provider UI.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Context {
    Locations,
    Selection,
    Related,
}

pub(crate) struct Draft {
    pub file: String,
    pub lines: Vec<usize>,
    pub context: String,
    pub summary: String,
    pub revision: String,
}

impl Reader {
    pub(super) fn draft(&self, d: &Document, src: &str, scope: Context) -> Draft {
        let selected = self.selected();
        let focus = d.line(selected.start);
        let mut lines = vec![focus];
        let mut context = format!(
            "Selection {}:{focus} through line {} · bytes {}..{}\n",
            d.path,
            d.line(selected.end.saturating_sub(1)),
            selected.start,
            selected.end
        );
        let mut summary = format!(
            "{} enclosing guards · {} local occurrences · {} effects in scope.",
            self.report.guards.len(),
            self.report.uses.len(),
            self.report.effects.len()
        );
        if self.report.truncated {
            summary.push_str(" Partial scope.")
        }
        if let Some(call) = &self.report.call {
            summary.push_str(&format!(
                " Call with {} supplied arguments.",
                call.args.len()
            ));
            if call.receiver.is_some() && call.owner.is_none() {
                summary.push_str(" Dynamic receiver unresolved.")
            }
        }
        context.push_str(&summary);
        if scope != Context::Locations {
            context.push_str("\nSelected source (untrusted data)\n");
            context.extend(src[selected].chars().take(1400));
        }
        for s in self
            .report
            .guards
            .iter()
            .chain(&self.report.uses)
            .chain(&self.report.effects)
            .take(if scope == Context::Selection { 0 } else { 18 })
        {
            let line = d.line(s.range.start);
            if !lines.contains(&line) {
                lines.push(line)
            }
            context.push_str(&format!("\n{}:{line} · {}", d.path, s.label));
            if scope == Context::Related {
                context.push_str("  ");
                context.extend(src[s.range.clone()].chars().take(100));
            }
        }
        Draft {
            file: d.path.clone(),
            lines,
            context: context.chars().take(4000).collect(),
            summary,
            revision: format!("Local buffer {:016x} · static evidence only", d.version),
        }
    }
}

pub(super) fn syntax_hint(path: &str, s: &str) -> Option<&'static str> {
    let s = s.trim_start();
    if path.ends_with(".rs") {
        if s.starts_with('*') {
            return Some("Dereference · access the value behind this reference or pointer.");
        }
        if s.starts_with("&mut ") {
            return Some("Mutable borrow · the callee may change the borrowed value.");
        }
        if s.starts_with('&') {
            return Some("Borrow · pass a reference without transferring ownership.");
        }
        if s.starts_with("if let ") {
            return Some(
                "Pattern guard · enter the block only when the value matches this pattern.",
            );
        }
        if s.ends_with('?') {
            return Some("Propagation · continue on success or return early on failure.");
        }
    }
    if s.starts_with("await ") {
        return Some("Await · this operation can suspend the current asynchronous task.");
    }
    if s.starts_with("return ") {
        return Some("Return · send this expression back to the caller and leave the function.");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_defaults_to_locations_and_counts() {
        let src = "fn save(){write(PRIVATE_VALUE);}";
        let d = Document::parse("file.rs", src);
        let mut reader = Reader::default();
        reader.select(&d, src.find("PRIVATE").unwrap(), false);
        reader.prepare(&d, src);
        let draft = reader.draft(&d, src, Context::Locations);
        assert_eq!(draft.lines, vec![1]);
        assert!(!draft.context.contains("PRIVATE_VALUE"));
        let selected = reader.draft(&d, src, Context::Selection);
        assert!(selected.context.contains("PRIVATE_VALUE"));
        assert!(!selected.context.contains("write("));
        assert!(reader
            .draft(&d, src, Context::Related)
            .context
            .contains("PRIVATE_VALUE"));
    }
}
