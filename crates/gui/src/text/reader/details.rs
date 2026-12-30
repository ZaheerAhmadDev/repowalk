use super::*;
use repowalk_core::reader::Site;

fn target_text(app: &App, s: &Symbol) -> Option<String> {
    if let Some(text) = app.editor_buffers.get(&s.file) {
        return Some(text.clone());
    }
    let root = app.repo.as_ref()?.canonicalize().ok()?;
    let path = root.join(&s.file).canonicalize().ok()?;
    if !path.starts_with(root) || path.metadata().ok()?.len() > 4_194_304 {
        return None;
    }
    std::fs::read_to_string(path).ok()
}
pub(super) fn excerpt(d: &Document, src: &str, site: &Site) -> String {
    let line = d.line(site.range.start);
    let s = src[d.row(src, line)].trim();
    format!("L{line}  {}", s.chars().take(84).collect::<String>())
}
impl Reader {
    fn sites(&mut self, ui: &mut Ui, d: &Document, src: &str, sites: &[Site]) {
        for s in sites.iter().take(150) {
            let selected = s
                .range
                .contains(&self.position.anchor.as_ref().unwrap().range.start);
            ui.small(s.label);
            if ui
                .selectable_label(selected, RichText::new(excerpt(d, src, s)).monospace())
                .clicked()
            {
                self.select(d, s.range.start, true)
            }
        }
        if sites.len() > 150 {
            ui.weak("First 150 sites shown.");
        }
    }
    pub(super) fn details(
        &mut self,
        ui: &mut Ui,
        d: &Document,
        src: &str,
        app: &App,
        idx: &Index,
        action: &mut Action,
    ) {
        ui.horizontal_wrapped(|ui| {
            for (pane, name) in [
                (Pane::Line, "Line"),
                (Pane::Values, "Values"),
                (Pane::Function, "Function"),
                (Pane::Paths, "What if"),
                (Pane::Run, "Run"),
                (Pane::Trail, "Trail"),
            ] {
                ui.selectable_value(&mut self.position.pane, pane, name);
            }
        });
        ui.separator();
        let selected = self.selected();
        let snippet = src.get(selected.clone()).unwrap_or_default();
        ScrollArea::vertical().id_salt(("code-facts",self.position.pane as u8)).show(ui,|ui|{
            if app.dirty_edits.contains(&d.path){ui.colored_label(t::warning(),"Unsaved buffer · indexed links may differ");}
            if self.position.pane==Pane::Trail{
                self.trail(ui,d,src,app,action);
                if ui.button("Manage saved stops").clicked(){*action=Action::Saved;}
                return
            }
            if self.position.pane==Pane::Run{self.evidence(ui,app,d,src,idx,action);return}
            if self.position.pane==Pane::Paths{
                self.scenario.prepare(d,&self.report);
                if let Some(at)=self.scenario.ui(ui,d,src,self.position.anchor.as_ref().unwrap().range.start){self.select(d,at,true);}
                return
            }
            if self.position.pane==Pane::Outline{
                t::section_header(ui,"File outline");
                ui.weak(format!("{} definitions · {} lines",self.outline.len(),d.starts.len()));
                let mut target=None;
                for &i in &self.outline{
                    let s=&idx.symbols[i];
                    let active=(s.start_line..=s.end_line).contains(&self.position.line);
                    if ui.selectable_label(active,format!("{}   {}–{}",s.name,s.start_line,s.end_line)).on_hover_text(&s.signature).clicked(){target=Some(s.start_line)}
                }
                if let Some(n)=target{self.line(d,src,n)}
                if ui.button("Expand all folds").clicked(){self.position.folded.clear();self.visible.clear();}
                return
            }
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(self.position.level>0,egui::Button::new("Shrink")).clicked(){self.position.level-=1}
                if ui.add_enabled(self.position.level+1<self.report.levels.len(),egui::Button::new("Grow")).clicked(){self.position.level+=1}
                if ui.button("Copy").clicked(){ui.ctx().copy_text(snippet.into());}
                if ui.button("Pin").clicked(){self.position.pin=Some(Arc::new((format!("{} · L{}",d.path,d.line(selected.start)),snippet.chars().take(4096).collect())))}
            });
            ui.colored_label(t::accent(),format!("{}  ·  L{}–{}",if self.position.level==0{self.report.syntax.as_str()}else{"Enclosing range"},d.line(selected.start),d.line(selected.end.saturating_sub(1))));
            ui.monospace(snippet.chars().take(160).collect::<String>());
            if let Some(hint)=explain::syntax_hint(&d.path,snippet){ui.label(hint);}
            ui.menu_button("Ask about selection",|ui|{
                ui.weak("Review and edit the draft before sending.");
                if ui.button("Locations and counts").clicked(){*action=Action::Ask(false);ui.close();}
                if ui.button("Include selected source and related lines").clicked(){*action=Action::Ask(true);ui.close();}
            });
            if self.report.truncated{ui.colored_label(t::warning(),"Large scope · partial evidence");}
            match self.position.pane{
                Pane::Line=>{
                    self.calls(ui,app,idx,src,action);
                    t::section_header(ui,"What gets us here?");
                    if self.report.guards.is_empty(){ui.weak("No enclosing guards found in this scope.");}
                    self.sites(ui,d,src,&self.report.guards.clone());
                    t::section_header(ui,"Nearby effects");
                    let effects:Vec<_>=self.report.effects.iter().filter(|s|d.line(s.range.end)>=self.position.line).take(5).cloned().collect();
                    self.sites(ui,d,src,&effects);
                }
                Pane::Values=>{
                    self.calls(ui,app,idx,src,action);
                    t::section_header(ui,"Local occurrences");
                    if self.report.uses.is_empty(){ui.weak("Select an identifier to see local uses. Dynamic aliases are unverified.");}
                    self.sites(ui,d,src,&self.report.uses.clone());
                }
                Pane::Function=>{
                    if let Some(scope)=&self.report.scope{
                        let count=|label|self.report.effects.iter().filter(|e|e.label==label).count();
                        ui.strong(format!("{} lines · {} calls · {} decisions",d.line(scope.end)-d.line(scope.start)+1,count("Call"),count("Decision")));
                        ui.label(format!("{} explicit returns · {} possible error exits · {} field or index writes",count("Return"),count("Error exit")+count("Propagate error"),count("Field or index write")));
                    }else{ui.weak("Select a function body for its local effects.");}
                    self.sites(ui,d,src,&self.report.effects.clone());
                }
                Pane::Trail|Pane::Run|Pane::Paths|Pane::Outline=>{}
            }
        });
    }

    fn calls(&mut self, ui: &mut Ui, app: &App, idx: &Index, src: &str, action: &mut Action) {
        let Some(call) = &self.report.call else {
            return;
        };
        let candidates = call.candidates(idx);
        t::section_header(ui, "Call target");
        if let Some(owner) = &call.owner {
            ui.strong(format!("{owner}::{}", call.name));
        }
        if candidates.is_empty() {
            ui.weak("Unresolved · no matching definition");
            return;
        }
        if candidates.len() != 1 || call.receiver.is_some() && call.owner.is_none() {
            ui.colored_label(t::warning(), "Possible targets · dispatch unverified");
        }
        for s in candidates.iter().take(8) {
            ui.label(format!("{} · L{}", s.file, s.start_line));
            ui.monospace(s.signature.chars().take(120).collect::<String>());
            ui.horizontal_wrapped(|ui| {
                if ui.button("Peek").clicked() {
                    if let Some(text) = target_text(app, s) {
                        self.peek = Some((
                            s.id.clone(),
                            text.lines()
                                .skip(s.start_line - 1)
                                .take((s.end_line + 1 - s.start_line).min(16))
                                .collect::<Vec<_>>()
                                .join("\n"),
                        ));
                    } else {
                        self.message = "Unable to load this definition".into()
                    }
                }
                if ui.button("Open").clicked() {
                    *action = Action::Open(s.file.clone(), s.start_line, None);
                }
                if ui.button("Pair arguments").clicked() {
                    let Some(text) = target_text(app, s) else {
                        self.message = "Unable to load the target".into();
                        return;
                    };
                    let other = Document::parse(&s.file, &text);
                    let params = other.parameters(&text, s.start_line, &s.name);
                    if let Some(params) = params.filter(|p| {
                        call.positional
                            && p.len() == call.args.len()
                            && (call.receiver.is_none() || call.owner.is_some())
                    }) {
                        let pairs = call
                            .args
                            .iter()
                            .zip(&params)
                            .map(|(a, p)| format!("{}  →  {}", &src[a.clone()], p.name))
                            .collect::<Vec<_>>()
                            .join("\n");
                        self.peek = Some((s.id.clone(), pairs));
                        let byte = self.position.anchor.as_ref().unwrap().range.start;
                        if let Some(p) = call.paired(&params, byte) {
                            self.position.pane = Pane::Values;
                            *action = Action::Open(
                                s.file.clone(),
                                other.line(p.span.start),
                                Some(p.span.start),
                            );
                        }
                    } else {
                        self.message =
                            "Cannot prove positional mapping for this signature or receiver".into()
                    }
                }
            });
        }
    }
}
