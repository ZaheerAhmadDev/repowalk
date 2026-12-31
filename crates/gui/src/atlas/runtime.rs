//! An optional, memory-only trace. Project adoption replaces the entire Atlas.
use super::{t, Catalog, Index};
use eframe::egui::{self, Ui};
use repowalk_core::{
    coverage::{self, Coverage},
    model::EdgeKind,
    trace::{self, Overlay},
};
use std::sync::{mpsc, Arc};

enum Import {
    Calls(Overlay),
    Lines(Coverage),
}

#[derive(Default)]
pub(crate) struct Runtime {
    pub previous: Option<Overlay>,
    pub coverage_revision: String,
    revision: String,
    pub overlay: Option<Overlay>,
    pub coverage: Option<Coverage>,
    lcov: bool,
    open: bool,
    json: String,
    pending: Option<mpsc::Receiver<Result<Import, String>>>,
    error: Option<String>,
}
impl Runtime {
    pub fn controls(&mut self, ui: &mut Ui, idx: &Arc<Index>, c: &Arc<Catalog>) -> bool {
        let mut changed = false;
        if ui
            .button("Runtime")
            .on_hover_text("Import call traces or LCOV line coverage")
            .clicked()
        {
            self.open = true;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result {
                        Ok(data) => {
                            match data {
                                Import::Calls(trace) => self.previous = self.overlay.replace(trace),
                                Import::Lines(cov) => {
                                    self.coverage_revision = self.revision.clone();
                                    self.coverage = Some(cov)
                                }
                            }
                            changed = true;
                            self.json.clear();
                            self.error = None;
                            self.open = false;
                        }
                        Err(e) => self.error = Some(e),
                    }
                }
                Err(mpsc::TryRecvError::Empty) => (),
                Err(_) => {
                    self.pending = None;
                    self.error = Some("Import interrupted.".into());
                }
            }
        }
        if let Some(o) = &self.overlay {
            let test = o
                .test
                .as_ref()
                .map_or(String::new(), |t| format!(" · test {t}"));
            ui.colored_label(t::success(),format!("{} @ {}{test}  ·  {} sites  ·  {} unmatched",o.run,o.revision,o.counts.len(),o.unmatched)).on_hover_text("Reported run and revision. Verify the snapshot matches. Static links absent from a run may still execute.");
            if ui.small_button("Clear trace").clicked() {
                self.overlay = None;
                self.previous = None;
                changed = true;
            }
        }
        if let Some(data) = &self.coverage {
            ui.colored_label(
                t::info(),
                format!(
                    "LCOV · {} line files · {} branch files · {} unmatched records",
                    data.files.len(),
                    data.branches.len(),
                    data.unmatched
                ),
            )
            .on_hover_text("Check Inspector → Run for line counts");
            if ui.small_button("Clear coverage").clicked() {
                self.coverage = None;
            }
        }
        if self.open {
            egui::Window::new("Import a runtime trace").default_width(540.).open(&mut self.open).show(ui.ctx(),|ui|{
                ui.horizontal(|ui|{
                    let old=self.lcov;
                    ui.selectable_value(&mut self.lcov,false,"Call trace");
                    ui.selectable_value(&mut self.lcov,true,"Line coverage");
                    if old!=self.lcov{self.error=None;}
                });
                if self.lcov {
                    ui.label("Run revision · full Git commit for Code and Review");
                    ui.add_enabled(self.pending.is_none(),egui::TextEdit::singleline(&mut self.revision));
                    ui.label("Paste LCOV text with repository-relative SF paths. Use TN for test labels and BRDA for branches. Review Inspector / Run for measured lines.");
                    ui.weak("No files are opened from these paths. Check the revision yourself. Unknown paths and out-of-range lines are skipped.");
                }else{
                ui.label("Paste a local JSON trace. Each target is the indexed definition ID (path:line). Values and arguments are unnecessary.");
                ui.monospace(r#"{"run":"checkout","revision":"abc123","calls":[{"file":"main.py","line":8,"target":"orders/checkout.py:7"}]}"#);
                ui.weak("The run and revision are supplied by you. Verify the revision before comparing. No execution or upload. A missing call does not imply dead code.");
                }
                ui.add(egui::TextEdit::multiline(&mut self.json).code_editor().desired_rows(7).desired_width(f32::INFINITY).char_limit(2_097_153));
                if let Some(e)=&self.error{ui.colored_label(t::warning(),e);}
                if self.pending.is_some(){ui.spinner();}
                else if ui.button(if self.lcov{"Load coverage"}else{"Match trace"}).clicked(){
                    let (tx,rx)=mpsc::channel();
                    self.pending=Some(rx);
                    let ctx=ui.ctx().clone();
                    let idx=idx.clone();
                    let c=c.clone();
                    let json=self.json.clone();
                    let lcov=self.lcov;
                    std::thread::spawn(move||{
                        if lcov{
                            let _=tx.send(coverage::lcov(&json,&idx).map(Import::Lines).map_err(|e|e.to_string()));
                            ctx.request_repaint();
                            return;
                        }
                        let sites=idx.edges.iter().enumerate().filter_map(|(i,e)|{
                            if e.kind!=EdgeKind::Call || !c.resolved(i){return None;}
                            let (file,line)=c.location(&idx,i)?;
                            Some((i,file,line?,e.callee.as_str()))
                        });
                        let _=tx.send(trace::match_trace(&json,sites).map(Import::Calls).map_err(|e|e.to_string()));
                        ctx.request_repaint();
                    });
                }
            });
        }
        changed
    }
}
