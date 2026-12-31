use super::{job, poll, Response, ScrollArea, Ui};
use repowalk_core::changes::activity;
use std::path::Path;
#[derive(Default)]
pub(super) struct Panel {
    pending: Option<Response<activity::Activity>>,
    report: Option<Result<activity::Activity, String>>,
}
impl Panel {
    pub fn show(&mut self, ui: &mut Ui, root: &Path, revision: &str, today: bool) {
        ui.collapsing("Frequently changed files", |ui| {
            if self.pending.is_none() && self.report.is_none() {
                let root=root.to_owned();
                let id=revision.to_owned();
                self.pending=Some(job(ui,move||activity::read(&root,&id,today)));
            }
            if let Some(result)=poll(&mut self.pending){self.report=Some(result);}
            match &self.report {
                None=>{ui.spinner();}
                Some(Err(e))=>{ui.weak(e);}
                Some(Ok(a))=>{
                    ui.weak(format!("{} non-merge commits from {} · top {} of {} paths by frequency, then changed lines. Renames count as deletion and addition.",a.commits,&revision[..9],a.files.len().min(30),a.files.len()));
                    ScrollArea::vertical().id_salt("activity-files").max_height(185.).show(ui,|ui|{
                        for file in a.files.iter().take(30) {
                            ui.collapsing(format!("{} commits   +{}  −{}    {}",file.commits(),file.added,file.removed,file.path.escape_debug()),|ui|{
                                ui.label(format!("Most frequent author email accounts for {} of {} commits. {} binary changes excluded from line totals.",file.leading_author,file.commits(),file.binary));
                                let pairs=a.together(file);
                                if pairs.is_empty(){ui.weak("No other path changed with this file twice.");}
                                else{
                                    ui.weak("Changed together in the same commits. This can include unrelated edits.");
                                    for (count,path) in pairs{ui.label(format!("{count} ×  {}",path.escape_debug()));}
                                }
                            });
                        }
                    });
                }
            }
        });
    }
}
