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
        for row in [
            [
                (Pane::Line, "Line"),
                (Pane::Values, "Values"),
                (Pane::Function, "Function"),
            ],
            [
                (Pane::Paths, "What if"),
                (Pane::Run, "Run"),
                (Pane::Trail, "Trail"),
            ],
        ] {
            ui.horizontal(|ui| {
                let size = egui::vec2(
                    (ui.available_width() - ui.spacing().item_spacing.x * 2.) / 3.,
                    26.,
                );
                for (pane, name) in row {
                    if ui
                        .add_sized(
                            size,
                            egui::Button::selectable(self.position.pane == pane, name),
                        )
                        .clicked()
                    {
                        self.position.pane = pane;
                    }
                }
            });
        }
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
                self.outline_ui(ui,d,src,idx);
                return
            }
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(self.position.level>0,egui::Button::new("Shrink")).clicked(){self.position.level-=1}
                if ui.add_enabled(self.position.level+1<self.report.levels.len(),egui::Button::new("Grow")).clicked(){self.position.level+=1}
                if ui.button("Copy").clicked(){ui.ctx().copy_text(snippet.into());}
                if ui.button("Pin").clicked(){self.position.pin=Some(Arc::new((format!("{} · L{}",d.path,d.line(selected.start)),snippet.chars().take(4096).collect())))}
            });
            ui.colored_label(t::accent(),format!("{}  ·  L{}–{}",if self.position.level==0{self.report.syntax.as_str()}else{"Enclosing range"},d.line(selected.start),d.line(selected.end.saturating_sub(1))));
            use crate::atlas::workspace::Depth;
            match app.workspace.depth(){
                Depth::Understand=>{
                    let count=self.report.guards.len();
                    if count==0{ui.weak("No surrounding checks found. Other code can still affect this line.");}
                    else {ui.label(format!("This line depends on {count} checks. Follow the highlighted lines to see why."));}
                    if self.report.call.as_ref().is_some_and(|c| c.indirect || c.receiver.is_some() && c.owner.is_none()){
                        ui.weak("The code alone does not tell us which function will run.");
                    }
                }
                Depth::Inspect=>{
                    ui.monospace(format!("{} · bytes {}..{}",d.path,selected.start,selected.end));
                    ui.weak(format!("Buffer {:016x} · {} guards · {} scope effects",d.version,self.report.guards.len(),self.report.effects.len()));
                }
                Depth::Develop=>{}
            }
            if self.position.level==0&&!self.report.explanation.is_empty(){
                ui.label(&self.report.explanation);
            }else{ui.monospace(snippet.chars().take(160).collect::<String>());}
            if let Some(hint)=explain::syntax_hint(&d.path,snippet){ui.label(hint);}
            ui.menu_button("Ask about selection",|ui|{
                ui.weak("Review and edit the draft before sending.");
                if ui.button("Locations and counts").clicked(){*action=Action::Ask(explain::Context::Locations);ui.close();}
                if ui.button("Selected source only").clicked(){*action=Action::Ask(explain::Context::Selection);ui.close();}
                if ui.button("Include selected source and related lines").clicked(){*action=Action::Ask(explain::Context::Related);ui.close();}
            });
            if self.report.truncated{ui.colored_label(t::warning(),"Large scope · partial evidence");}
            match self.position.pane{
                Pane::Line=>{
                    self.calls(ui,app,idx,src,action);
                    t::section_header(ui,if app.workspace.depth()==Depth::Understand{"Why can this line run?"}else{"What gets us here?"});
                    if self.report.guards.is_empty(){ui.weak("No enclosing guards found in this scope.");}
                    self.sites(ui,d,src,&self.report.guards.clone());
                    t::section_header(ui,"Nearby effects");
                    let effects:Vec<_>=self.report.effects.iter().filter(|s|d.line(s.range.end)>=self.position.line).take(5).cloned().collect();
                    self.sites(ui,d,src,&effects);
                }
                Pane::Values=>{
                    if let Some(binding)=self.slice.as_ref().and_then(|view|view.binding.as_ref()){
                        if ui.button("Trace uses in caller").clicked(){
                            *action=caller_uses(app,binding).unwrap_or_else(||{
                                self.message="Caller changed or closed. Trace the call again.".into();
                                Action::None
                            });
                        }
                    }
                    self.slice_controls(ui,d,src);
                    if self.position.level==0 && !self.report.uses.is_empty() && app.analysis.is_some() &&
                        ui.add_enabled(!app.dirty_edits.contains(&d.path),egui::Button::new("Trace indexed value")).on_hover_text("Open indexed references and available data transfers").on_disabled_hover_text("Save and refresh the index first").clicked(){
                        *action=Action::Lineage;
                    }
                    self.calls(ui,app,idx,src,action);
                    if !self.report.transfers.is_empty(){
                        t::section_header(ui,"Related assignments");
                        ui.weak("Inputs can be transformed. Select a related value to continue.");
                        self.sites(ui,d,src,&self.report.transfers.clone());
                    }
                    if let Some(state)=self.field_state.take(){
                        ui.strong(format!("Writes to {} · {}",state.name,state.writes.len()));
                        ui.weak("Direct writes in this class or impl, in source order. Instances and execution order may differ.");
                        for write in &state.writes{
                            ui.label(&write.method);
                            for guard in &write.guards{ui.weak(format!("{} · {}",guard.label,excerpt(d,src,guard)));}
                            self.sites(ui,d,src,std::slice::from_ref(&write.site));
                        }
                        if state.partial{ui.weak("Partial list · inspection limit reached");}
                        self.field_state=Some(state);
                    }else if d.field_name(src,selected.start).is_some() && ui.button("Find writes to this field").clicked(){
                        self.field_state=d.field_state(src,selected.start);
                        if self.field_state.is_none(){self.message="Select a direct self or this field in a class or impl.".into();}
                    }
                    if self.report.lifecycle.len()>1 {
                        ui.collapsing("Object lifecycle",|ui|{
                            ui.weak("Between direct assignments in source order. Branches, aliases and cleanup are uncertain.");
                            for event in self.report.lifecycle.clone(){
                                for guard in &event.conditions{
                                    ui.weak(format!("{} · {}",guard.label,excerpt(d,src,guard)));
                                }
                                self.sites(ui,d,src,&[event.site]);
                            }
                        });
                    }
                    let writes=self.report.uses.iter().filter(|s|s.writes_member()).count();
                    if writes>0{
                        t::section_header(ui,"Local state in source order");
                        ui.weak(format!("{writes} direct field or index writes. Method calls and aliases may also change state."));
                    }else{
                        t::section_header(ui,"Local occurrences");
                    }
                    if self.report.uses.is_empty(){ui.weak("Select an identifier to see local uses. Dynamic aliases are unverified.");}
                    self.sites(ui,d,src,&self.report.uses.clone());
                }
                Pane::Function=>{
                    if let Some(scope)=&self.report.scope{
                        let count=|label|self.report.effects.iter().filter(|e|e.label==label).count();
                        ui.strong(format!("{} lines · {} calls · {} decisions",d.line(scope.end)-d.line(scope.start)+1,count("Call"),count("Decision")));
                        ui.label(format!("{} explicit returns · {} possible error exits · {} field or index writes",count("Return"),count("Error exit")+count("Propagate error"),count("Field or index write")));
                    }else{ui.weak("Select a function body for its local effects.");}
                    self.references(ui,app,idx,action);
                    self.sites(ui,d,src,&self.report.effects.clone());
                }
                Pane::Trail|Pane::Run|Pane::Paths|Pane::Outline=>{}
            }
        });
    }

    fn references(&self, ui: &mut Ui, app: &App, idx: &Index, action: &mut Action) {
        let Some(sym) = self.symbol(idx).map(|i| &idx.symbols[i]) else {
            return;
        };
        if let Some(cfg) = app
            .analysis
            .as_ref()
            .and_then(|a| a.cfgs.iter().find(|c| c.symbol == sym.id))
        {
            ui.weak(format!(
                "Cyclomatic {} · maximum nesting {} · cognitive {}",
                cfg.cyclomatic, cfg.max_nesting, cfg.cognitive
            ));
        }
        let c = &app.atlas.catalog;
        let Some(&id) = c.ids.get(&sym.id) else {
            return;
        };
        let mut rows = vec![];
        let mut tentative = 0;
        for i in c.incoming_calls(idx, id) {
            if idx.edges[i].confidence != repowalk_core::model::Confidence::Exact || !c.resolved(i)
            {
                tentative += 1;
                continue;
            }
            if let Some((file, Some(line))) = c.location(idx, i) {
                rows.push((file, line, idx.edges[i].caller.as_str()))
            }
        }
        rows.sort_by_key(|&(path, line, _)| (!repowalk_core::walk::test_path(path), path, line));
        let distinct = rows
            .iter()
            .map(|&(p, _, caller)| (p, caller))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        ui.label(format!(
            "{} indexed sites · {} caller names · {tentative} tentative",
            rows.len(),
            distinct
        ));
        ui.collapsing("Callers and related tests", |ui| {
            ui.weak("Static links only. Run shows recorded evidence.");
            for &(file, line, name) in rows.iter().take(60) {
                let prefix = if repowalk_core::walk::test_path(file) {
                    "Test · "
                } else {
                    ""
                };
                if ui
                    .button(format!("{prefix}{name} · {file}:{line}"))
                    .clicked()
                {
                    *action = Action::Open(file.into(), line, None)
                }
            }
            if rows.is_empty() {
                ui.weak("No verified caller locations in this index.");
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
            if call.lexical_target.is_some() {
                ui.weak("Declared in this class. Runtime overrides are possible.");
            }
        }
        if call.indirect {
            ui.weak("Local callable · its runtime target is unknown.");
            return;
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
                let byte = self.position.anchor.as_ref().unwrap().range.start;
                let inside = call.args.iter().any(|a| a.contains(&byte));
                let can_pair = candidates.len() == 1
                    && call.positional
                    && (call.receiver.is_none() || call.owner.is_some());
                let pair = ui
                    .add_enabled(
                        can_pair,
                        egui::Button::new(if inside {
                            "Follow argument"
                        } else {
                            "Pair arguments"
                        }),
                    )
                    .on_disabled_hover_text(
                        "A unique target and direct positional arguments are required",
                    )
                    .clicked();
                let direct = call
                    .args
                    .iter()
                    .find(|arg| arg.contains(&byte))
                    .filter(|arg| {
                        self.position.level == 0
                            && self.report.uses.iter().any(|site| site.range == **arg)
                    });
                let trace = self.position.pane == Pane::Values
                    && inside
                    && ui
                        .add_enabled(
                            can_pair && direct.is_some(),
                            egui::Button::new("Trace parameter uses"),
                        )
                        .on_disabled_hover_text(
                            "Select a plain identifier in a unique positional call",
                        )
                        .clicked();
                let returned = self.position.pane == Pane::Values
                    && ui
                        .add_enabled(can_pair, egui::Button::new("Trace return inputs"))
                        .on_hover_text("Inspect the inputs of a single directly returned name")
                        .clicked();
                if pair || trace || returned {
                    let Some(text) = target_text(app, s) else {
                        self.message = "Unable to load the target".into();
                        return;
                    };
                    let other = Document::parse(&s.file, &text);
                    let mut params = other.parameters(&text, s.start_line, &s.name);
                    if call.lexical_target.is_some() && call.receiver.as_deref() == Some("self") {
                        if let Some(values) = params
                            .as_mut()
                            .filter(|v| v.first().is_some_and(|p| p.name == "self"))
                        {
                            values.remove(0);
                        } else {
                            params = None;
                        }
                    }
                    if let Some(params) = params.filter(|p| {
                        call.positional
                            && p.len() == call.args.len()
                            && (call.receiver.is_none() || call.owner.is_some())
                    }) {
                        if returned {
                            let Some(span) = other.returned_name(&text, s.start_line, &s.name)
                            else {
                                self.message =
                                    "No single direct return found. Inspect the source.".into();
                                return;
                            };
                            let origin = format!(
                                "{} · L{} ← {} returns {}",
                                self.position.anchor.as_ref().unwrap().path,
                                self.position.line,
                                call.name,
                                &text[span.clone()]
                            );
                            let inputs = other.local_slice(&text, span.start, Direction::Inputs);
                            *action = Action::Open(
                                s.file.clone(),
                                other.line(span.start),
                                Some(ArgumentJump {
                                    binding: self.cached.as_ref().and_then(|d| {
                                        d.result_binding(src, call).map(|r| d.anchor(r))
                                    }),
                                    parameter: other.anchor(span),
                                    trace: Some((origin, Direction::Inputs, inputs)),
                                }),
                            );
                            return;
                        }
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
                            let evidence = direct.filter(|_| trace).map(|arg| {
                                let origin = format!(
                                    "{} · L{} · {} → {}::{}",
                                    self.position.anchor.as_ref().unwrap().path,
                                    self.position.line,
                                    &src[arg.clone()],
                                    call.name,
                                    p.name
                                );
                                let uses = other.local_slice(
                                    &text,
                                    p.span.start,
                                    repowalk_core::reader::slice::Direction::Outputs,
                                );
                                (origin, Direction::Outputs, uses)
                            });
                            self.position.pane = Pane::Values;
                            *action = Action::Open(
                                s.file.clone(),
                                other.line(p.span.start),
                                Some(ArgumentJump {
                                    binding: None,
                                    parameter: other.anchor(p.span.clone()),
                                    trace: evidence,
                                }),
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

fn caller_uses(app: &App, binding: &Anchor) -> Option<Action> {
    let src = app.editor_buffers.get(&binding.path)?;
    let doc = Document::parse(&binding.path, src);
    if doc.version != binding.version {
        return None;
    }
    let line = doc.line(binding.range.start);
    let name = src.get(binding.range.clone())?;
    let uses = doc.local_slice(src, binding.range.start, Direction::Outputs);
    Some(Action::Open(
        binding.path.clone(),
        line,
        Some(ArgumentJump {
            binding: None,
            parameter: binding.clone(),
            trace: Some((
                format!("Direct result → {name} · L{line}"),
                Direction::Outputs,
                uses,
            )),
        }),
    ))
}
