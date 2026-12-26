//! Compare project-wide file links independently of the live Atlas index.
mod maps;
mod proof;
use super::{job, poll, t, tag_color, Comparison, Response};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use repowalk_core::changes::architecture::Report;
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub(super) struct Project {
    open: bool,
    loading: Option<Response<Report>>,
    report: Option<Result<Report, String>>,
    only_related: bool,
    visible: Vec<usize>,
    selected: Option<String>,
    tab: u8,
    maps: maps::Maps,
    proof: Option<proof::Proof>,
}

impl Project {
    pub fn show(&mut self, ui: &mut Ui, c: &Arc<Comparison>, root: &Path) -> Option<usize> {
        if ui.button("Compare architecture").on_hover_text("Index both sides in memory. Local Git only. Up to 20,000 supported files and 128 MiB per side.").clicked(){
            self.open=true;
            if self.loading.is_none() && !matches!(self.report,Some(Ok(_))){
                self.report=None;
                let snapshot=c.clone();
                let dir=root.to_owned();
                self.loading=Some(job(ui,move||snapshot.architecture(&dir)));
            }
        }
        if !self.open {
            return None;
        }
        let mut refresh = false;
        if let Some(data) = poll(&mut self.loading) {
            self.report = Some(data);
            refresh = true;
            self.only_related = true;
            if let Some(Ok(report)) = &self.report {
                self.maps.initialize(report);
                self.visible = filtered_links(report, true);
                self.tab = 4;
            }
        }
        let mut pick = None;
        let mut feedback = None;
        let mut select = |paths: &[&str]| {
            pick = paths.iter().find_map(|p| {
                c.changes
                    .iter()
                    .position(|ch| ch.path == *p || ch.previous.as_deref() == Some(*p))
            });
            if pick.is_none() {
                feedback=Some("No direct patch for this file. Its relationships may have changed through another definition.".to_owned());
            }
        };
        egui::Window::new("Architecture changes")
            .default_size([960.,570.]).open(&mut self.open).vscroll(true).show(ui.ctx(),|ui|{
                let r=match &self.report{
                    None=>{ui.horizontal(|ui|{ui.spinner();ui.label("Reading local Git objects and resolving both graphs…");});return;}
                    Some(Err(e))=>{ui.colored_label(t::warning(),e);return;}
                    Some(Ok(r))=>r,
                };
                if let Some(proof)=&mut self.proof{
                    if let Some(msg)=&self.selected{ui.colored_label(t::warning(),msg);}
                    if proof.show(ui,c,root,&mut select){self.proof=None;self.selected=None;}
                    return;
                }

                ui.horizontal_wrapped(|ui|{
                    ui.selectable_value(&mut self.tab,4,"Maps");
                    for (i,(title,count)) in [("File links",r.links.len()),("Cycle groups",r.cycles.len()),("Lost callers",r.lost.len()),("Entry points and tests",r.affected.len())].iter().enumerate(){
                        ui.selectable_value(&mut self.tab,i as u8,format!("{title}  {count}"));
                    }
                });
                ui.weak(format!("{} to {} source files · {} to {} unresolved or ambiguous sites excluded. Static analysis includes unique name matches.",r.files[0],r.files[1],r.gaps[0],r.gaps[1]));
                if let Some(msg)=&self.selected{ui.colored_label(t::warning(),msg);}
                ui.separator();
                let mut inspect=|row|{self.proof=Some(proof::Proof::new(r,self.tab,row));self.selected=None;};
                if self.tab==4 {
                    self.maps.show(ui,r,&mut select);
                } else if self.tab==0 {
                    links(ui,r,&mut self.visible,&mut self.only_related,refresh,&mut inspect);
                }else{
                    consequences(ui,r,self.tab,&mut inspect);
                }
            });
        if feedback.is_some() || pick.is_some() {
            self.selected = feedback;
        }
        if pick.is_some() {
            self.proof = None;
            self.open = false;
        }
        pick
    }
}

fn filtered_links(r: &Report, only_related: bool) -> Vec<usize> {
    r.links
        .iter()
        .enumerate()
        .filter(|(_, e)| !only_related || e.status != ' ')
        .map(|(i, _)| i)
        .collect()
}
fn links(
    ui: &mut Ui,
    r: &Report,
    visible: &mut Vec<usize>,
    only_related: &mut bool,
    mut refresh: bool,
    inspect: &mut impl FnMut(usize),
) {
    if ui
        .checkbox(only_related, "Only changed links and neighbors")
        .changed()
    {
        refresh = true;
    }
    if refresh {
        *visible = filtered_links(r, *only_related);
    }
    ui.weak("Hover for evidence. Select a link to compare source evidence and open the patch.");
    ui.columns(2, |cols| {
        cols[0].strong("Before");
        cols[1].strong("After");
    });
    if visible.is_empty() {
        ui.weak("No matching cross-file dependencies.");
    }
    ScrollArea::vertical()
        .id_salt("project-links")
        .max_height(390.)
        .show_rows(ui, t::row_height(), visible.len(), |ui, range| {
            for &i in &visible[range] {
                let link = &r.links[i];
                let (label, ink) = tag_color(ui, link.status);
                ui.columns(2, |cols| {
                    for (col, ev) in cols.iter_mut().zip([&link.before, &link.after]) {
                        let Some(ev) = ev else {
                            col.weak("—");
                            continue;
                        };
                        let hint = format!(
                            "{} depends on {}\n{} exact · {} by name · {}",
                            link.from,
                            link.to,
                            ev.exact,
                            ev.inferred,
                            ev.first_call.map_or("Import only".into(), |l| format!(
                                "First call at line {l}"
                            ))
                        );
                        let text = format!(
                            "{label}   {}  >  {}   ({})",
                            link.from,
                            link.to,
                            ev.exact + ev.inferred
                        );
                        if col
                            .add(
                                egui::Button::new(RichText::new(text).color(ink))
                                    .fill(t::with_alpha(ink, 18))
                                    .truncate()
                                    .min_size(egui::vec2(col.available_width(), t::row_height())),
                            )
                            .on_hover_text(hint)
                            .clicked()
                        {
                            inspect(i);
                        }
                    }
                });
            }
        });
}
fn consequences(ui: &mut Ui, r: &Report, tab: u8, inspect: &mut impl FnMut(usize)) {
    let count = match tab {
        1 => {
            ui.weak("New or changed groups of mutually reachable files. Group membership can change when files move.");
            r.cycles.len()
        }
        2 => {
            ui.weak("These definitions lost their last resolved static call. Dynamic use is unknown. The line refers to the target revision.");
            r.lost.len()
        }
        _ => {
            ui.weak("Shortest distance to a changed file in the target graph. Test names are suggestions. No execution measured.");
            r.affected.len()
        }
    };
    if count == 0 {
        ui.weak("No matching evidence in this comparison.");
    }
    ScrollArea::vertical()
        .id_salt(("consequences", tab))
        .max_height(360.)
        .show_rows(ui, t::row_height(), count, |ui, range| {
            for i in range {
                match tab {
                    1 => {
                        let group = &r.cycles[i];
                        let label = group.join("  ·  ");
                        if ui
                            .add(egui::Button::new(&label).truncate())
                            .on_hover_text(&label)
                            .clicked()
                        {
                            inspect(i);
                        }
                    }
                    2 => {
                        let (path, name, line) = &r.lost[i];
                        if ui.link(format!("{path}:{line}   {name}")).clicked() {
                            inspect(i);
                        }
                    }
                    _ => {
                        let (path, target, hops) = &r.affected[i];
                        let kind = if repowalk_core::walk::test_path(path) {
                            "Possible test"
                        } else {
                            "Entry point"
                        };
                        let reason = match hops {
                            0 => "directly changed".to_owned(),
                            1 => format!("1 hop to {target}"),
                            _ => format!("{hops} hops to {target}"),
                        };
                        if ui.link(format!("{kind}   {path}   ·   {reason}")).clicked() {
                            inspect(i);
                        }
                    }
                }
            }
        });
}
