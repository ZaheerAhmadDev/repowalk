//! Local snapshot comparisons never take over the active repository.
use super::{job, poll, t, Response};
use eframe::egui::{self, ScrollArea, Ui};
use repowalk_core::changes::architecture::{self, Boundaries, Point};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Timeline {
    open: bool,
    loading: Option<Response<Vec<Point>>>,
    token: Option<Arc<()>>,
    rows: Option<Result<Vec<Point>, String>>,
}

impl Timeline {
    pub fn show(&mut self, ui: &mut Ui, root: &Path) -> Option<(String, String)> {
        if ui
            .button("Timeline")
            .on_hover_text("Analyze up to 8 local commits affecting this folder")
            .clicked()
        {
            let token = Arc::downgrade(self.token.insert(Arc::new(())));
            let path = root.to_owned();
            self.open = true;
            self.rows = None;
            self.loading = Some(job(ui, move || {
                architecture::timeline(&path, || token.upgrade().is_none())
            }));
        }
        if !self.open {
            return None;
        }
        if let Some(result) = poll(&mut self.loading) {
            self.rows = Some(result);
        }
        let mut pair = None;
        egui::Window::new("Architecture timeline").default_size([780.,510.]).open(&mut self.open).vscroll(true).show(ui.ctx(),|ui|{
            ui.weak("Latest eight local snapshots, newest first. Bars show resolved cross-file links, including unique name matches. Compare uses the next older row, which may not be the direct parent.");
            match &self.rows{
                None=>{ui.spinner();ui.label("Reading committed source…");}
                Some(Err(err))=>{ui.colored_label(t::warning(),err);}
                Some(Ok(rows))=>{
                    let max=rows.iter().map(|p|p.links).max().unwrap_or(0).max(1);
                    for (i,p) in rows.iter().enumerate(){
                        ui.separator();
                        ui.horizontal(|ui|{
                            if let Some(old)=rows.get(i+1){
                                if ui.button("Compare").on_hover_text(format!("{} to {}",old.commit.id,p.commit.id)).clicked(){pair=Some((old.commit.id.clone(),p.commit.id.clone()));}
                            }
                            ui.monospace(&p.commit.date);
                            ui.colored_label(t::info(),&p.commit.id[..9]).on_hover_text(&p.commit.id);
                            ui.add(egui::Label::new(&p.commit.subject).truncate()).on_hover_text(&p.commit.subject);
                        });
                        ui.horizontal_wrapped(|ui|{
                            ui.add(egui::ProgressBar::new(p.links as f32/max as f32).desired_width(158.).text(format!("Links {}",p.links)));
                            ui.label(format!("Files {}   ·   Function names {}   ·   Cycle groups {}   ·   Gaps {}",p.files,p.definitions,p.cycles,p.gaps));
                            if let Some(old)=rows.get(i+1){
                                let delta=p.links as i64-old.links as i64;
                                ui.colored_label(if delta<0{t::danger()}else if delta>0{t::success()}else{t::text_secondary()},format!("{delta:+} links"));
                            }
                        });
                    }
                    if rows.len()<2{ui.weak("At least two commits are needed for a comparison.");}
                }
            }
        });
        if pair.is_some() {
            self.open = false;
        }
        if !self.open {
            self.token = None;
            self.loading = None;
        }
        pair
    }
}

type Lines = Vec<(usize, String)>;

#[derive(Default)]
pub(crate) struct Services {
    open: bool,
    input: String,
    roots: Vec<PathBuf>,
    loading: Option<Response<Arc<Boundaries>>>,
    token: Option<Arc<()>>,
    report: Option<Result<Arc<Boundaries>, String>>,
    selected: Option<usize>,
    reading: Option<Response<Lines>>,
    source: Option<Result<Lines, String>>,
}

impl Services {
    pub(crate) fn show(&mut self, ui: &mut Ui, root: &Path, recent: &[String]) {
        if ui
            .button("Services")
            .on_hover_text("Match HTTP paths across committed local projects")
            .clicked()
        {
            self.open = true;
            if self.roots.is_empty() {
                self.roots.push(root.to_owned());
            }
        }
        if !self.open {
            return;
        }
        if let Some(r) = poll(&mut self.loading) {
            self.report = Some(r);
        }
        if let Some(r) = poll(&mut self.reading) {
            self.source = Some(r);
        }
        let mut open = self.open;
        egui::Window::new("Service connections").open(&mut open).default_size([880.,560.]).vscroll(true).show(ui.ctx(),|ui|{
            ui.weak("Add up to five other checkouts. Scan reads each local HEAD. Uncommitted edits are excluded. No network or project execution.");
            let mut remove=None;
            for (i,root) in self.roots.iter().enumerate(){
                ui.horizontal(|ui|{
                    ui.strong(format!("P{}",i+1));
                    if i>0 && ui.small_button("Remove").clicked(){remove=Some(i);}
                    ui.add(egui::Label::new(root.display().to_string()).truncate()).on_hover_text(root.display().to_string());
                });
            }
            if let Some(i)=remove{self.roots.remove(i);self.clear();}
            ui.horizontal_wrapped(|ui|{
                if self.roots.len()<6{
                    ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Absolute path to a Git checkout").desired_width(323.));
                    ui.menu_button("Recent",|ui|{
                        for name in recent{
                            if ui.button(name).clicked(){self.input.clone_from(name);ui.close();}
                        }
                    });
                    let path=PathBuf::from(self.input.trim());
                    if ui.add_enabled(path.is_absolute()&&!self.roots.contains(&path),egui::Button::new("Add")).clicked(){
                        self.roots.push(path);self.input.clear();self.clear();
                    }
                }
                if self.loading.is_some(){
                    ui.spinner();
                    if ui.button("Cancel").clicked(){self.clear();}
                }else if ui.add_enabled(self.roots.len()>=2,egui::Button::new("Scan commits")).clicked(){
                    self.clear();
                    let roots=self.roots.clone();
                    let token=Arc::downgrade(self.token.insert(Arc::new(())));
                    self.loading=Some(job(ui,move||Ok(Arc::new(architecture::boundaries(&roots,||token.upgrade().is_none())?))));
                }
            });
            match &self.report{
                Some(Ok(report))=>self.results(ui,&report.clone()),
                Some(Err(e))=>{ui.colored_label(t::warning(),e);}
                None=>{}
            }
        });
        self.open = open;
        if !open {
            self.loading = None;
            self.token = None;
        }
    }

    fn clear(&mut self) {
        self.report = None;
        self.loading = None;
        self.token = None;
        self.selected = None;
        self.reading = None;
        self.source = None;
    }

    fn results(&mut self, ui: &mut Ui, r: &Arc<Boundaries>) {
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (i, p) in r.projects.iter().enumerate() {
                ui.colored_label(
                    t::info(),
                    format!("P{}   {}  ·  {} sites", i + 1, &p.head[..9], p.endpoints),
                )
                .on_hover_text(format!("{}\n{}", p.root.display(), p.head));
            }
        });
        ui.strong(format!("Possible HTTP connections   {}", r.pairs.len()));
        ui.weak("Same literal path only. Verify HTTP methods, host, deployment and routing. Select either side to read its commit.");
        if r.limited || r.projects.iter().any(|p| p.limited) {
            ui.colored_label(
                t::warning(),
                "Partial results. Signal or connection limit reached.",
            );
        }
        if r.pairs.is_empty() {
            ui.weak("No shared literal request and route paths found across projects.");
        }
        ScrollArea::vertical()
            .id_salt("service-matches")
            .auto_shrink([false, true])
            .max_height(190.)
            .show_rows(ui, t::row_height(), r.pairs.len(), |ui, range| {
                for &(from, to) in &r.pairs[range] {
                    ui.horizontal(|ui| {
                        for (index, id) in [from, to].into_iter().enumerate() {
                            let s = &r.sites[id];
                            let width = if index == 0 {
                                ui.available_width() * 0.47
                            } else {
                                ui.label("to");
                                ui.available_width()
                            };
                            let label = format!(
                                "P{}  {}  {}   ·   {}:{}",
                                s.project + 1,
                                s.api,
                                s.path,
                                s.file,
                                s.line
                            );
                            if ui
                                .add_sized(
                                    [width, t::row_height()],
                                    egui::Button::selectable(self.selected == Some(id), &label)
                                        .truncate(),
                                )
                                .on_hover_text(&label)
                                .clicked()
                            {
                                self.selected = Some(id);
                                self.source = None;
                                let scan = r.clone();
                                self.reading = Some(job(ui, move || scan.excerpt(id)));
                            }
                        }
                    });
                }
            });
        if let Some(i) = self.selected {
            let s = &r.sites[i];
            ui.separator();
            ui.strong(format!(
                "P{}  {}:{}   ·   {}",
                s.project + 1,
                s.file,
                s.line,
                &r.projects[s.project].head[..10]
            ));
            if !s.handlers.is_empty() {
                ui.weak(format!("Named callbacks   {}", s.handlers.join("  ·  ")));
            }
            match &self.source {
                Some(Ok(lines)) => {
                    ScrollArea::both()
                        .id_salt(("service-source", i))
                        .max_height(215.)
                        .show(ui, |ui| {
                            for (n, text) in lines {
                                let mut label =
                                    egui::RichText::new(format!("{n:4}    {text}")).monospace();
                                if *n == s.line {
                                    label = label.strong().color(t::info());
                                }
                                ui.add(egui::Label::new(label).extend());
                            }
                        });
                }
                Some(Err(e)) => {
                    ui.colored_label(t::warning(), e);
                }
                None => {
                    ui.spinner();
                }
            }
        }
    }
}
