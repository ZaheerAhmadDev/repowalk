use super::{job, poll, Comparison, Response, ScrollArea, Ui};
use repowalk_core::changes::checklist::Review;
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub(super) struct Checklist {
    prompt: String,
    pending: Option<Response<Review>>,
    report: Option<Result<Review, String>>,
}

impl Checklist {
    pub fn reset(&mut self) {
        self.report = None;
        self.pending = None;
    }
    pub fn show(&mut self, ui: &mut Ui, root: &Path, c: &Arc<Comparison>) -> Option<usize> {
        let mut jump = None;
        ui.collapsing("Check a change against its prompt",|ui|{
            ui.weak("One requirement per line. Local keyword matches suggest files to review. They cannot prove a requirement was met.");
            if ui.add(eframe::egui::TextEdit::multiline(&mut self.prompt).desired_rows(2).desired_width(f32::INFINITY).hint_text("Example: apply shipping discounts")).changed(){self.reset();}
            if let Some(result)=poll(&mut self.pending){ self.report=Some(result); }
            ui.horizontal_wrapped(|ui|{
                if self.pending.is_some(){ui.spinner(); ui.label("Reading changed files…");}
                else if ui.button("Build checklist").clicked(){
                    let c=c.clone();
                    let root=root.to_owned();
                    let prompt=self.prompt.clone();
                    self.report=None;
                    self.pending=Some(job(ui,move||Ok(c.checklist(&root,&prompt))));
                }
                if let Some(Ok(report))=&self.report{
                    if ui.button("Copy Markdown").on_hover_text("Includes the prompt and changed source excerpts. Review before sharing.").clicked(){ui.ctx().copy_text(report.markdown());}
                    ui.weak(format!("{} changed test paths · {} omitted files · no run evidence",report.files.iter().filter(|f|f.test).count(),report.omitted));
                }
            });
            if let Some(Err(error))=&self.report{ui.label(error);}
            let Some(Ok(report))=&self.report else{return};
            if report.truncated_prompt{ui.label("Only the first 32 clauses and 200 characters per requirement were checked.");}
            ScrollArea::vertical().id_salt("intent-review").max_height(195.).show(ui,|ui|{
                let mut link=|ui:&mut Ui,i:usize,index:Option<usize>|{
                    let file=&report.files[i];
                    if ui.link(format!("{} {}",file.status,file.path)).clicked(){jump=Some(file.file);}
                    if let Some(message)=&file.unavailable{ui.weak(message);}
                    else if let Some(first)=index.and_then(|j|file.findings.get(j)){ui.weak(first);} else if index.is_none(){ui.weak("Path match only");}
                };
                for r in &report.requirements{
                    ui.strong(&r.request);
                    if r.possible_prohibition{
                        ui.label("Possible prohibition. Check additions and removals for conflicts.");
                    }
                    if r.leads.is_empty(){ui.weak("No keyword match. Inspect the full patch and check behavior manually.");}
                    for (&i,&index) in r.leads.iter().zip(&r.finding_indices){link(ui,i,index);}
                }
                let mut outside=(0..report.files.len()).filter(|&i|!report.linked(i)).peekable();
                if outside.peek().is_some(){
                    ui.strong(if report.requirements.is_empty(){"Changed paths"}else{"Check scope · no keyword match"});
                    for i in outside{link(ui,i,Some(0));}
                }
            });
        });
        jump
    }
}
