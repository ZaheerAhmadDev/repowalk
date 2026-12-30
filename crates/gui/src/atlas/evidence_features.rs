//! Local feature groups. Labels can be corrected without modifying the scan.
use super::*;
use repowalk_core::features::Endpoint;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Browser {
    pub active: bool,
    pub scan: bool,
    filter: String,
    edit: Option<(String, String)>,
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
        ui.weak("Groups use the first literal path segment after API and version prefixes. Assign two paths the same label to combine them. Names are local to this project.");
        ui.add(
            egui::TextEdit::singleline(&mut self.filter).hint_text("Filter features and routes"),
        );
        let filter = self.filter.trim().to_lowercase();
        let mut grouped: BTreeMap<&str, Vec<&Endpoint>> = BTreeMap::new();
        for e in endpoints {
            let name = names.get(&e.path).unwrap_or(&e.suggested);
            if name.to_lowercase().contains(&filter) || e.path.to_lowercase().contains(&filter) {
                grouped.entry(name).or_default().push(e);
            }
        }
        ui.strong(format!("{} candidate features", grouped.len()));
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
                    ui.push_id(*group, |ui| {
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
                                    if ui.small_button("Assign feature").clicked() {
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
