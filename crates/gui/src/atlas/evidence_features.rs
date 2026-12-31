//! Local feature groups. Labels can be corrected without modifying the scan.
use super::*;
use repowalk_core::features::Endpoint;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Browser {
    pub active: bool,
    pub scan: bool,
    filter: String,
    by_handler: bool,
    gaps: bool,
    edit: Option<(String, String)>,
}

fn handler<'a>(e: &Endpoint, inv: &'a Inventory) -> Option<(usize, &'a str)> {
    let mut routes = e
        .signals
        .iter()
        .map(|&i| &inv.signals[i])
        .filter(|s| s.kind == "Route");
    let first = routes.next()?;
    let name = first.callbacks.last()?.as_str();
    (!name.is_empty()
        && routes
            .all(|s| s.file == first.file && s.callbacks.last().map(String::as_str) == Some(name)))
    .then_some((first.file, name))
}

impl Browser {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        endpoints: &[Endpoint],
        names: &mut BTreeMap<String, String>,
        inv: &Inventory,
        idx: &Index,
        action: &mut Option<Action>,
    ) -> Option<String> {
        ui.heading("Feature Explorer");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.by_handler, false, "By feature");
            ui.selectable_value(&mut self.by_handler, true, "By handler");
            ui.checkbox(&mut self.gaps,"Test gaps").on_hover_text("Keep paths with no test request or an explicit route method without a matching test request.");
        });
        if self.by_handler {
            ui.weak("Same last named callback and registration file. Dynamic or conflicting targets stay separate from named handlers.");
            self.edit = None;
        } else {
            ui.weak("Groups use the first literal path segment after API and version prefixes. Assign two paths the same label to combine them. Names are local to this project.");
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.filter).hint_text("Filter features and routes"),
        );
        let filter = self.filter.trim().to_lowercase();
        let mut grouped: BTreeMap<std::borrow::Cow<'_, str>, Vec<&Endpoint>> = BTreeMap::new();
        for e in endpoints {
            if self.gaps && !e.test_requests.is_empty() && e.unmatched_methods(inv).is_empty() {
                continue;
            }
            let name = if self.by_handler {
                handler(e, inv).map_or(
                    std::borrow::Cow::Borrowed("Unknown or multiple handlers"),
                    |(file, name)| {
                        std::borrow::Cow::Owned(format!("{name} · {}", idx.files[file].path))
                    },
                )
            } else {
                std::borrow::Cow::Borrowed(names.get(&e.path).unwrap_or(&e.suggested).as_str())
            };
            if name.to_lowercase().contains(&filter) || e.path.to_lowercase().contains(&filter) {
                grouped.entry(name).or_default().push(e);
            }
        }
        ui.strong(format!(
            "{} {}",
            grouped.len(),
            if self.by_handler {
                "handler groups"
            } else {
                "candidate features"
            }
        ));
        if grouped.is_empty() {
            ui.weak("No matching literal routes or requests. Search symbols or inspect dynamic route registration manually.");
        }
        let mut selected = None;
        let mut update = None;
        ScrollArea::vertical()
            .id_salt("feature-groups")
            .max_height(380.)
            .show(ui, |ui| {
                for (group, rows) in grouped.iter().take(100) {
                    ui.push_id(group, |ui| {
                        egui::CollapsingHeader::new(format!(
                            "{}    ·    {} paths",
                            group,
                            rows.len()
                        ))
                        .id_salt("paths")
                        .default_open(grouped.len() == 1)
                        .show(ui, |ui| {
                            for e in rows.iter().take(80) {
                                ui.horizontal_wrapped(|ui| {
                                    ui.colored_label(t::accent(), &e.path);
                                    if ui.small_button("Follow journey").clicked() {
                                        selected = Some(e.path.clone());
                                    }
                                    if !self.by_handler
                                        && ui.small_button("Assign feature").clicked()
                                    {
                                        self.edit = Some((e.path.clone(), group.to_string()));
                                    }
                                });
                                if let Some((path, name)) = &mut self.edit {
                                    if *path == e.path {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.add(egui::TextEdit::singleline(name).char_limit(64));
                                            if ui
                                                .add_enabled(
                                                    !name.trim().is_empty(),
                                                    egui::Button::new("Save group"),
                                                )
                                                .clicked()
                                            {
                                                update = Some((
                                                    path.clone(),
                                                    Some(name.trim().to_owned()),
                                                ));
                                            }
                                            if ui.button("Reset group").clicked() {
                                                update = Some((path.clone(), None));
                                            }
                                        });
                                    }
                                }
                                for &i in e.signals.iter().take(12) {
                                    let signal = &inv.signals[i];
                                    let file = &idx.files[signal.file].path;
                                    if ui
                                        .link(format!(
                                            "{} · {} · {}:{}",
                                            signal.kind, signal.name, file, signal.line
                                        ))
                                        .clicked()
                                    {
                                        *action = Some(Action::Source(file.clone(), signal.line));
                                    }
                                }
                                let missing=e.unmatched_methods(inv);
                                if !missing.is_empty(){
                                    ui.weak(format!("No matching literal test request for {}",missing.join(", ")));
                                } else if e.test_requests.is_empty(){ui.weak("No literal test request found.");}
                                if !e.test_requests.is_empty() {
                                    ui.push_id(&e.path,|ui|{
                                        ui.collapsing(format!("{} test request sites",e.test_requests.len()),|ui|{
                                            ui.weak("Same literal path in test files. Compare the method and service. Execution is unknown.");
                                            for &i in e.test_requests.iter().take(20) {
                                                let site=&inv.signals[i];
                                                let file=&idx.files[site.file].path;
                                                if ui.link(format!("{} · {file}:{}",site.name,site.line)).clicked(){
                                                    *action=Some(Action::Source(file.clone(),site.line));
                                                }
                                            }
                                            if e.test_requests.len()>20{ui.weak("First 20 sites shown.");}
                                        });
                                    });
                                }
                                if e.signals.len() > 12 {
                                    ui.weak("First 12 sites shown. Open the journey for more.");
                                }
                            }
                            if rows.len() > 80 {
                                ui.weak("First 80 paths shown. Filter to narrow.");
                            }
                        });
                    });
                }
                if grouped.len() > 100 {
                    ui.weak("First 100 groups shown. Filter to narrow.");
                }
            });
        if let Some((path, name)) = update {
            if let Some(name) = name {
                names.insert(path, name);
            } else {
                names.remove(&path);
            }
            self.edit = None;
        }
        selected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouping_is_scoped_to_the_registration_file() {
        let mut inv = Inventory::default();
        let routes = |file| discover::Signal {
            file,
            kind: "Route",
            name: "router.get  /buy".into(),
            line: 2,
            callbacks: vec!["auth".into(), "pay".into()],
            branches: None,
        };
        inv.signals = vec![routes(0), routes(0)];
        let e = repowalk_core::features::candidates(&inv).remove(0);
        assert_eq!(handler(&e, &inv), Some((0, "pay")));
        inv.signals[1].file = 1;
        assert_eq!(handler(&e, &inv), None);
        inv.signals[1].file = 0;
        inv.signals[1].callbacks.clear();
        assert_eq!(handler(&e, &inv), None);
    }
}
