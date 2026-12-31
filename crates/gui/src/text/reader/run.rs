use super::*;

impl Reader {
    pub(super) fn evidence(
        &mut self,
        ui: &mut Ui,
        app: &App,
        d: &Document,
        src: &str,
        idx: &Index,
        action: &mut Action,
    ) {
        let run = &app.atlas.runtime;
        let c = &app.atlas.catalog;
        let Some(head) = c.head.as_ref() else {
            ui.weak(
                "A Git commit is required for source checks. Atlas can inspect unverified reports.",
            );
            return;
        };
        ui.monospace(format!("Index · {}", &head[..10]));
        if ui.button("Verify this buffer against Git").clicked() {
            self.verified = app
                .repo
                .as_ref()
                .filter(|root| repowalk_core::changes::matches_revision(root, head, &d.path, src))
                .map(|_| d.anchor(0..0));
            if self.verified.is_none() {
                self.message = "This buffer could not be matched to the indexed revision".into()
            }
        }
        let checked = self.verified.as_ref() == Some(&d.anchor(0..0));
        if !checked {
            ui.weak("Verify this file to associate measurements with its source.");
        }
        if let Some(cov) = &run.coverage {
            t::section_header(ui, "Line coverage");
            if run.coverage_revision.trim() != head {
                ui.colored_label(
                    t::warning(),
                    "Revision missing or different. Reload LCOV with the full commit.",
                );
            } else if checked {
                let mut measured = false;
                for m in cov
                    .files
                    .get(&d.path)
                    .into_iter()
                    .flatten()
                    .filter(|m| m.line == self.position.line)
                {
                    measured = true;
                    ui.label(format!(
                        "{} · {} hits at L{}",
                        m.test.as_deref().unwrap_or("Unnamed test"),
                        m.hits,
                        m.line
                    ));
                }
                if !measured {
                    ui.weak("Unmeasured for this line");
                }
                if let Some(b) = cov
                    .branches
                    .get(&d.path)
                    .and_then(|rows| rows.get(&self.position.line))
                {
                    ui.label(format!(
                        "Branches at L{} · {} taken · {} zero · {} block unreached",
                        self.position.line, b.taken, b.zero, b.block_unreached
                    ));
                    if b.taken < b.total() {
                        ui.weak("At least one reported outcome was never taken. Check the condition and its alternative.");
                    }
                } else {
                    ui.weak(
                        "No branch records at this line. A line hit cannot show which outcome ran.",
                    );
                }
            }
        }
        let Some(trace) = &run.overlay else {
            ui.weak("Use Runtime to import ordered calls. Load a second run to compare.");
            return;
        };
        t::section_header(ui, "Recorded calls");
        ui.label(format!("{} · {} events", trace.run, trace.events.len()));
        if trace.revision != *head {
            ui.colored_label(t::warning(), "Recording revision differs from this index.");
            return;
        }
        if let Some(previous) = &run.previous {
            if previous.revision == trace.revision {
                let first = previous
                    .events
                    .iter()
                    .zip(&trace.events)
                    .position(|(a, b)| a != b || a.is_none())
                    .unwrap_or_else(|| previous.events.len().min(trace.events.len()));
                if first == previous.events.len() && first == trace.events.len() {
                    ui.label(format!("Same matched sequence as {}", previous.run));
                } else {
                    ui.label(format!(
                        "First difference or unknown vs {} · event {}",
                        previous.run,
                        first + 1
                    ));
                }
            } else {
                ui.weak("Previous run uses a different revision.");
            }
        }
        if !checked {
            return;
        }
        ui.weak("Reported order · open a file to verify its buffer. Unmatched calls retain their position.");
        for (k, event) in trace.events.iter().enumerate().take(500) {
            if let Some((i, file, line)) =
                event.and_then(|i| c.location(idx, i).map(|(f, l)| (i, f, l.unwrap_or(1))))
            {
                let label = format!("{}  {}:{} → {}", k + 1, file, line, idx.edges[i].callee);
                if ui
                    .selectable_label(file == d.path && line == self.position.line, label)
                    .clicked()
                {
                    *action = Action::Open(file.to_owned(), line, None)
                }
            } else {
                ui.weak(format!("{} · Unmatched", k + 1));
            }
        }
        if trace.events.len() > 500 {
            ui.weak("Showing the first 500 events.");
        }
    }
}
