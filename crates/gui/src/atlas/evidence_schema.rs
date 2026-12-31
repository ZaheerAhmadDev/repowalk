//! Explicit, read-only DDL exploration within the opened project.
use super::{egui, mpsc, t, Action, ScrollArea};
use repowalk_core::schema::{self, Schema};
use std::path::Path;
type Loaded = Result<Option<(String, Schema)>, String>;

#[derive(Default)]
pub(super) struct Browser {
    pending: Option<mpsc::Receiver<Loaded>>,
    data: Option<(String, Schema)>,
    error: Option<String>,
    selected: usize,
    history: Vec<usize>,
}
fn load(root: &Path) -> anyhow::Result<Option<(String, Schema)>> {
    let Some(path) = rfd::FileDialog::new()
        .set_directory(root)
        .add_filter("SQL", &["sql"])
        .pick_file()
    else {
        return Ok(None);
    };
    let path = path.canonicalize()?;
    let root = root.canonicalize()?;
    let relative = path
        .strip_prefix(root)
        .map_err(|_| anyhow::anyhow!("Choose SQL inside this project"))?;
    let file = relative
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Expected a UTF-8 path"))?
        .replace(std::path::MAIN_SEPARATOR, "/");
    Ok(Some((file, schema::read(&path)?)))
}
impl Browser {
    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        root: &Path,
        action: &mut Option<Action>,
    ) -> bool {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(Some(data)) => {
                            self.data = Some(data);
                            self.history.clear();
                            self.selected = 0;
                        }
                        Ok(None) => {}
                        Err(e) => self.error = Some(e),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.error = Some("SQL reader closed".into());
                }
                Err(_) => {}
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.pending.is_none(), egui::Button::new("Open SQL schema"))
                .on_hover_text(
                    "Inspect CREATE TABLE statements in a local file without executing SQL",
                )
                .clicked()
            {
                self.error = None;
                let root = root.to_owned();
                let (tx, rx) = mpsc::channel();
                self.pending = Some(rx);
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ = tx.send(load(&root).map_err(|e| e.to_string()));
                    ctx.request_repaint();
                });
            }
            if self.pending.is_some() {
                ui.spinner();
            }
            if self.data.is_some() && ui.button("Back to search").clicked() {
                self.data = None;
            }
            if let Some(e) = &self.error {
                ui.colored_label(t::warning(), e);
            }
        });
        let Some((path, s)) = &self.data else {
            return false;
        };
        ui.strong(format!(
            "{path} · {} tables · {} skipped statements",
            s.tables.len(),
            s.skipped
        ));
        ui.weak("Unquoted CREATE TABLE declarations and single and composite foreign keys. This file may differ from the deployed database.");
        let Some(current) = s.tables.get(self.selected) else {
            return true;
        };
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.history.is_empty(),
                    egui::Button::new("Previous table"),
                )
                .clicked()
            {
                self.selected = self.history.pop().unwrap();
                return;
            }
            egui::ComboBox::from_label("Table")
                .selected_text(&current.name)
                .show_ui(ui, |ui| {
                    for (i, table) in s.tables.iter().enumerate() {
                        if ui
                            .selectable_label(
                                i == self.selected,
                                format!("{} · L{}", table.name, table.line),
                            )
                            .clicked()
                        {
                            next = Some(i);
                        }
                    }
                });
        });
        ScrollArea::vertical()
            .id_salt(("schema", current.line))
            .max_height(340.)
            .show(ui, |ui| {
                let mut panel = |ui: &mut egui::Ui, side: usize| {
                    ui.strong(["Referenced by", "Selected table", "References"][side]);
                    ui.separator();
                    if side == 1 {
                        ui.colored_label(t::accent(), &current.name);
                        if ui
                            .link(format!("Declaration · L{}", current.line))
                            .clicked()
                        {
                            *action = Some(Action::Source(path.clone(), current.line));
                        }
                        if current.columns.len() > 100 {
                            ui.weak("First 100 columns");
                        }
                        for column in current.columns.iter().take(100) {
                            ui.monospace(column);
                        }
                        return;
                    }
                    let mut count = 0;
                    for (i, table) in s.tables.iter().enumerate() {
                        if side == 2 && i != self.selected {
                            continue;
                        }
                        for link in &table.links {
                            if side == 0 && !link.table.eq_ignore_ascii_case(&current.name) {
                                continue;
                            }
                            count += 1;
                            if count > 100 {
                                ui.weak("First 100 relationships");
                                return;
                            }
                            let mut candidates =
                                s.tables.iter().enumerate().filter(|(_, target)| {
                                    target.name.eq_ignore_ascii_case(&link.table)
                                });
                            let resolved = candidates.next().filter(|(_, target)| {
                                candidates.next().is_none()
                                    && has_columns(target, link)
                            });
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                let label = format!(
                                    "{}.{} → {}.{}",
                                    table.name, link.column, link.table, link.target
                                );
                                if let Some((j, _)) = resolved {
                                    if ui.button(label).clicked() {
                                        next = Some(if side == 0 { i } else { j });
                                    }
                                } else {
                                    ui.label(label);
                                    ui.colored_label(t::warning(), "Unresolved target");
                                }
                                if ui.link(format!("Reference · L{}", link.line)).clicked() {
                                    *action = Some(Action::Source(path.clone(), link.line));
                                }
                            });
                        }
                    }
                    if count == 0 {
                        ui.weak("None declared here");
                    }
                };
                if ui.available_width() > 540. {
                    ui.columns(3, |cols| {
                        for (i, col) in cols.iter_mut().enumerate() {
                            panel(col, i);
                        }
                    });
                } else {
                    for i in [1, 0, 2] {
                        panel(ui, i);
                    }
                }
            });
        if let Some(i) = next.filter(|&i| i != self.selected) {
            self.history.push(self.selected);
            self.selected = i;
        }
        true
    }
}

fn has_columns(table: &schema::Table, link: &schema::Link) -> bool {
    let mut missing: std::collections::BTreeSet<_> = link
        .target_columns
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect();
    for column in &table.columns {
        missing.remove(&column.to_ascii_lowercase());
    }
    missing.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    #[test]
    fn schema_follows_reference_and_returns_to_the_registration() {
        follow(
            "create table shop(id int);\ncreate table orders(shop_id int references shop(id));",
            "orders.shop_id → shop.id",
        );
    }

    #[test]
    fn schema_follows_composite_only_if_all_columns_exist() {
        follow(
            "create table shop(id int, org int);\ncreate table orders(a int, b int, \
             foreign key(a,b) references shop(ORG,id));",
            "orders.(a, b) → shop.(ORG, id)",
        );
        let data = schema::parse(
            "create table shop(id int); create table orders(a int, b int, \
             foreign key(a,b) references shop(org,id));",
        )
        .unwrap();
        assert!(!has_columns(&data.tables[0], &data.tables[1].links[0]));
    }

    fn follow(sql: &str, label: &str) {
        let schema = schema::parse(sql).unwrap();
        let browser = Browser {
            data: Some(("db.sql".into(), schema)),
            ..Default::default()
        };
        let mut h = Harness::builder()
            .with_size(egui::vec2(800., 550.))
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, (browser, action)| {
                    browser.show(ui, Path::new("."), action);
                },
                (browser, None),
            );
        h.get_by_label(label).click();
        h.run_steps(3);
        assert_eq!(h.state().0.selected, 1);
        h.get_by_label("Previous table").click();
        h.run_steps(3);
        assert_eq!(h.state().0.selected, 0);
        h.set_size(egui::vec2(360., 600.));
        h.run_steps(3);
        h.get_by_label("Reference · L2").click();
        h.run_steps(3);
        assert!(matches!(&h.state().1,Some(Action::Source(path,2)) if path=="db.sql"));
    }
}
