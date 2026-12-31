//! Compare ordered imported identifiers with a bounded, inferred journey.
//! An edge can occur under multiple possible handlers. Never pick one by order.
use super::super::journey::Journey;
use super::{egui, t, ScrollArea};
use repowalk_core::trace::Overlay;

#[derive(Default)]
pub(super) struct Comparison<'a> {
    pub head: Option<&'a str>,
    pub trace: Option<&'a Overlay>,
    pub previous: Option<&'a Overlay>,
}

fn find_step(j: &Journey, event: Option<usize>) -> Result<usize, &'static str> {
    let edge = event.ok_or("Unmatched call")?;
    let mut candidates = j
        .steps
        .iter()
        .enumerate()
        .filter(|(_, s)| s.edge == Some(edge));
    let (i, _) = candidates
        .next()
        .ok_or("No matching step in this journey")?;
    if candidates.next().is_some() {
        return Err("Multiple possible steps");
    }
    Ok(i)
}

impl Comparison<'_> {
    pub(super) fn show(&self, ui: &mut egui::Ui, j: &Journey, cursor: &mut usize) {
        ui.collapsing("Compare recorded calls", |ui| {
            let Some(trace) = self.trace else {
                ui.weak("Import a call trace with Runtime using the full indexed Git commit.");
                return;
            };
            ui.strong(format!(
                "{} · {} · {} events",
                trace.run,
                trace.revision,
                trace.events.len()
            ));
            if self.head != Some(trace.revision.as_str()) {
                ui.colored_label(
                    t::warning(),
                    "Missing or different Git revision. Cannot compare this recording.",
                );
                return;
            }
            ui.weak(
                "Reported order for the entire run. Matching call sites cannot establish \
                     which route ran. Verify source buffers in Code.",
            );
            if let Some(previous)=self.previous{
                if previous.revision!=trace.revision {
                    ui.weak("Previous recording is from a different revision. Counts are separate.");
                }else{
                    ui.collapsing(format!("Compare counts · {} → {}",previous.run,trace.run),|ui|{
                        let mut changes=0;
                        for (i,step) in j.steps.iter().enumerate(){
                            let Some(edge)=step.edge else{continue};
                            if find_step(j,Some(edge))!=Ok(i){continue;}
                            let before=previous.counts.get(&edge).copied().unwrap_or(0);
                            let after=trace.counts.get(&edge).copied().unwrap_or(0);
                            if before!=after {
                                changes+=1;
                                if ui.link(format!("{before} → {after} · {}",step.detail)).clicked(){*cursor=i;}
                            }
                        }
                        if changes==0{ui.weak("No count changes at uniquely matched steps.");}
                        ui.weak(format!("Unmatched events · {} → {}. Zero means unobserved, not unreachable.",previous.unmatched,trace.unmatched));
                    });
                }
            }
            ScrollArea::vertical()
                .id_salt(("recorded-calls", &j.path, &trace.run, &trace.revision))
                .max_height(t::row_height() * 6.)
                .auto_shrink([false, true])
                .show_rows(ui, t::row_height(), trace.events.len(), |ui, range| {
                    for k in range {
                        let event = k + 1;
                        match find_step(j, trace.events[k]) {
                            Ok(i) => {
                                let label = format!(
                                    "Event {event} · Step {} · {}",
                                    i + 1,
                                    j.steps[i].detail
                                );
                                let button =
                                    egui::Button::new(&label).selected(*cursor == i).truncate();
                                if ui
                                    .add_sized([ui.available_width(), t::row_height()], button)
                                    .on_hover_text(label)
                                    .clicked()
                                {
                                    *cursor = i;
                                }
                            }
                            Err(reason) => {
                                let label = format!("Event {event} · {reason}");
                                let row = egui::Label::new(&label).truncate();
                                ui.add_sized([ui.available_width(), t::row_height()], row)
                                    .on_hover_text(label);
                            }
                        }
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::journey::Step;
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn compares_unique_edges_in_run_order_only_for_the_indexed_revision() {
        let head = "a".repeat(40);
        let raw = format!(
            r#"{{"run":"sample","revision":"{head}","calls":[
            {{"file":"api.py","line":4,"target":"pay.py:1"}},
            {{"file":"api.py","line":4,"target":"unknown"}},
            {{"file":"api.py","line":4,"target":"pay.py:1"}},
            {{"file":"api.py","line":4,"target":"log.py:2"}},
            {{"file":"api.py","line":7,"target":"other.py:1"}}
        ]}}"#
        );
        let trace = repowalk_core::trace::match_trace(
            &raw,
            [
                (2, "api.py", 4, "pay.py:1"),
                (3, "api.py", 4, "log.py:2"),
                (4, "api.py", 7, "other.py:1"),
            ]
            .into_iter(),
        )
        .unwrap();
        let call = |edge| Step {
            file: 0,
            line: 4,
            role: "Call",
            detail: "call".into(),
            depth: 2,
            branches: None,
            edge: Some(edge),
        };
        let j = Journey {
            steps: vec![call(3), call(2), call(3)],
            ..Default::default()
        };
        let mut h = Harness::builder()
            .with_size(egui::vec2(610., 450.))
            .allow_missing_glyphs()
            .build_ui_state(
                move |ui, (revision, cursor): &mut (Option<String>, usize)| {
                    Comparison {
                        head: revision.as_deref(),
                        trace: Some(&trace),
                        previous: Some(&trace),
                    }
                    .show(ui, &j, cursor);
                },
                (None, 0),
            );
        h.get_by_label("Compare recorded calls").click();
        h.run_steps(12);
        assert!(h.query_by_label_contains("Missing or different").is_some());
        h.state_mut().0 = Some("b".repeat(40));
        h.run_steps(3);
        assert!(h.query_by_label_contains("Event 1").is_none());
        h.state_mut().0 = Some(head);
        h.run_steps(3);
        for label in [
            "Event 1 · Step 2",
            "Event 2 · Unmatched",
            "Event 4 · Multiple possible",
            "Event 5 · No matching",
        ] {
            assert!(h.query_by_label_contains(label).is_some(), "{label}");
        }
        h.get_by_label_contains("Event 3 · Step 2").click();
        h.run_steps(3);
        assert_eq!(h.state().1, 1);
    }
}
