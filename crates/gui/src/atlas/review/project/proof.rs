//! Evidence always reads from the selected comparison side, including history.
use super::{job, poll, t, Comparison, Report, Response};
use eframe::egui::{self, ScrollArea, Ui};
use std::{path::Path, sync::Arc};

struct Anchor {
    before: bool,
    file: String,
    line: Option<usize>,
    reason: String,
}

type Lines = Vec<(usize, String)>;
pub(super) struct Proof {
    title: String,
    anchors: Vec<Anchor>,
    patches: Vec<String>,
    current: usize,
    loading: Option<Response<Lines>>,
    lines: Option<Result<Lines, String>>,
}

impl Proof {
    pub fn new(r: &Report, tab: u8, row: usize) -> Self {
        let mut anchors = Vec::new();
        let mut patches = Vec::new();
        let mut links = Vec::new();
        let title = match tab {
            1 => {
                patches.extend(r.cycles[row].iter().cloned());
                links = r.cycle_links(row);
                "Dependencies inside the cycle group".to_owned()
            }
            2 => {
                let (file, name, line) = &r.lost[row];
                let (caller, site, confidence) = &r.former[row];
                patches.extend([caller.clone(), file.clone()]);
                anchors.push(Anchor {
                    before: true,
                    file: caller.clone(),
                    line: Some(*site),
                    reason: format!("Former call to {name} · {confidence:?}"),
                });
                anchors.push(Anchor {
                    before: false,
                    file: file.clone(),
                    line: Some(*line),
                    reason: format!("Definition of {name} · no remaining resolved calls"),
                });
                "Possible lost caller · dynamic use unknown".to_owned()
            }
            3 => {
                let (path, target, _) = &r.affected[row];
                patches.push(target.clone());
                links = r.witness(path);
                anchors.push(Anchor {
                    before: false,
                    file: target.clone(),
                    line: None,
                    reason: "Changed file".into(),
                });
                format!("{} to {} · shortest static path", path, target)
            }
            _ => {
                let e = &r.links[row];
                patches.extend([e.from.clone(), e.to.clone()]);
                links.push(row);
                "File dependency evidence".to_owned()
            }
        };
        let mut ordered = Vec::new();
        for index in links {
            let e = &r.links[index];
            for (before, site) in [(true, e.before.as_ref()), (false, e.after.as_ref())] {
                if before && tab != 0 {
                    continue;
                }
                if let Some(ev) = site {
                    ordered.push(Anchor {
                        before,
                        file: e.from.clone(),
                        line: ev.first_call,
                        reason: format!(
                            "Uses {} · {} exact · {} by name",
                            e.to, ev.exact, ev.inferred
                        ),
                    });
                }
            }
        }
        ordered.append(&mut anchors);
        Self {
            title,
            anchors: ordered,
            patches,
            current: 0,
            loading: None,
            lines: None,
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        c: &Arc<Comparison>,
        root: &Path,
        select: &mut impl FnMut(&[&str]),
    ) -> bool {
        let mut back = false;
        ui.horizontal_wrapped(|ui| {
            back = ui.button("Back to comparison").clicked();
            if ui.button("Review patch").clicked() {
                select(&self.patches.iter().map(String::as_str).collect::<Vec<_>>());
            }
            ui.strong(&self.title);
        });
        ui.weak("Select a step for its source. For imports without a line, the first 50 lines are shown. Working tree and staged contents may change after comparison.");
        ScrollArea::vertical()
            .id_salt("proof-steps")
            .max_height(164.)
            .auto_shrink([false, true])
            .show_rows(ui, t::row_height(), self.anchors.len(), |ui, range| {
                for i in range {
                    let step = &self.anchors[i];
                    let side = if step.before { "Before" } else { "After" };
                    let line = step.line.map_or(String::new(), |n| format!(":{n}"));
                    let text = format!(
                        "{}   {side}    {}{line}     ·     {}",
                        i + 1,
                        step.file,
                        step.reason
                    );
                    if ui
                        .add(egui::Button::selectable(i == self.current, &text).truncate())
                        .on_hover_text(text)
                        .clicked()
                    {
                        self.current = i;
                        self.lines = None;
                        self.loading = None;
                    }
                }
            });
        let Some(step) = self.anchors.get(self.current) else {
            return back;
        };
        if self.lines.is_none() && self.loading.is_none() {
            let snap = c.clone();
            let dir = root.to_owned();
            let (before, file, line) = (step.before, step.file.clone(), step.line);
            self.loading = Some(job(ui, move || snap.excerpt(&dir, before, &file, line)));
        }
        if let Some(result) = poll(&mut self.loading) {
            self.lines = Some(result);
        }
        ui.separator();
        match &self.lines {
            None => {
                ui.spinner();
            }
            Some(Err(err)) => {
                ui.colored_label(t::warning(), err);
            }
            Some(Ok(lines)) => {
                if lines.is_empty() {
                    ui.weak("Source unavailable at this location.");
                }
                ScrollArea::both()
                    .id_salt(("proof-lines", self.current))
                    .max_height(220.)
                    .show(ui, |ui| {
                        for (n, text) in lines {
                            let mut label =
                                egui::RichText::new(format!("{n:4}   {text}")).monospace();
                            if step.line == Some(*n) {
                                label = label.color(t::info()).strong();
                            }
                            ui.add(egui::Label::new(label).extend());
                        }
                    });
            }
        }
        back
    }
}
