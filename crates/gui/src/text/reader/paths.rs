use super::*;
use repowalk_core::reader::paths::{reach, Assumptions, Paths, Reach};
#[derive(Default)]
pub(super) struct Scenario {
    identity: Option<Anchor>,
    paths: Paths,
    pub choices: Assumptions,
    reference: Option<Assumptions>,
}
impl Scenario {
    pub fn prepare(&mut self, d: &Document, r: &Report) {
        let id = d.anchor(r.scope.clone().unwrap_or_default());
        if self.identity.as_ref() != Some(&id) {
            *self = Self {
                identity: Some(id),
                paths: d.paths(r),
                ..Self::default()
            };
        }
    }
    pub fn excluded(&self, d: &Document, line: usize) -> bool {
        self.paths.steps.iter().any(|(site, g)| {
            d.line(site.range.start) == line && reach(g, &self.choices) == Reach::Excluded
        })
    }
    pub fn ui(&mut self, ui: &mut Ui, d: &Document, src: &str, current: usize) -> Option<usize> {
        let mut jump = None;
        ui.weak(
            "Hypothetical · filter by guard outcomes. Steps follow source order. No code runs.",
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Keep for comparison").clicked() {
                self.reference = Some(self.choices.clone())
            }
            if ui.button("Reset").clicked() {
                self.choices.clear();
                self.reference = None;
            }
        });
        t::section_header(ui, "Assume");
        if self.paths.conditions.is_empty() {
            ui.weak("No supported guards for these statements.");
        }
        for (&at, s) in &self.paths.conditions {
            ui.monospace(format!(
                "L{}  {}",
                d.line(at),
                src[s.range.clone()].chars().take(100).collect::<String>()
            ));
            ui.horizontal(|ui| {
                let mut choice = self.choices.get(&at).copied();
                ui.selectable_value(&mut choice, None, "Unknown");
                ui.selectable_value(&mut choice, Some(true), "True");
                ui.selectable_value(&mut choice, Some(false), "False");
                if let Some(v) = choice {
                    self.choices.insert(at, v);
                } else {
                    self.choices.remove(&at);
                }
            });
        }
        t::section_header(ui, "Effects in source order");
        let eligible: Vec<_> = self
            .paths
            .steps
            .iter()
            .filter(|(_, g)| reach(g, &self.choices) != Reach::Excluded)
            .map(|(s, _)| s.range.start)
            .collect();
        ui.horizontal(|ui| {
            if ui.button("Previous").clicked() {
                jump = eligible.iter().copied().rev().find(|b| *b < current);
            }
            if ui.button("Next step").clicked() {
                jump = eligible.iter().copied().find(|b| *b > current);
            }
        });
        for (s, g) in &self.paths.steps {
            let state = reach(g, &self.choices);
            let (color, label) = match state {
                Reach::Possible => (t::success(), "Possible"),
                Reach::Excluded => (t::text_muted(), "Skipped"),
                Reach::Conditional => (t::warning(), "Depends"),
            };
            let change = self
                .reference
                .as_ref()
                .map(|a| reach(g, a))
                .filter(|a| *a != state)
                .map_or(String::new(), |a| format!(" · was {a:?}"));
            ui.colored_label(color, format!("{label} · {}{change}", s.label));
            if ui
                .selectable_label(s.range.contains(&current), details::excerpt(d, src, s))
                .clicked()
            {
                jump = Some(s.range.start)
            }
        }
        jump
    }
}
