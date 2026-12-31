//! Explicit, local evidence search. Keep the last results until the next
//! request. Snapshot and cancellation belong to the current repository.
#[path = "evidence_features.rs"]
mod features;
#[path = "evidence_recorded.rs"]
mod recorded;
#[path = "evidence_schema.rs"]
mod schema;
#[path = "evidence_sequence.rs"]
mod sequence;
use super::{questions::Intent, t, App, Index, Mode, Selection};
use eframe::egui::{self, ScrollArea};
use repowalk_core::{
    analysis::Analysis,
    discover::{self, Inventory},
};
use std::{
    collections::BTreeSet,
    sync::{mpsc, Arc},
};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Hit {
    score: usize,
    kind: &'static str,
    name: String,
    file: String,
    line: usize,
    variable: Option<usize>,
}

fn search(
    index: &Index,
    analysis: Option<&Analysis>,
    signals: Option<&Inventory>,
    query: &str,
) -> Vec<Hit> {
    let (intent, term) = Intent::parse(query);
    let q = term.to_lowercase();
    let mut hits = BTreeSet::new();
    let mut add = |kind: &'static str, name: &str, file: &str, line, variable| {
        let lower = name.to_lowercase();
        let score = if q.is_empty() || lower == q {
            0
        } else if lower.starts_with(&q) {
            1
        } else if lower.contains(&q) {
            2
        } else if kind.to_ascii_lowercase().contains(&q) {
            3
        } else if file.to_lowercase().contains(&q) {
            4
        } else {
            return;
        };
        if !intent.matches(kind, lower == q) {
            return;
        }
        hits.insert(Hit {
            score,
            kind,
            name: name.into(),
            file: file.into(),
            line,
            variable,
        });
        if hits.len() > 300 {
            hits.pop_last();
        }
    };
    if !q.is_empty() {
        for f in &index.files {
            add(
                if super::data::test_path(&f.path) {
                    "Possible test"
                } else {
                    "File"
                },
                &f.path,
                &f.path,
                0,
                None,
            );
        }
        for s in &index.symbols {
            add("Symbol", &s.name, &s.file, s.start_line, None);
        }
        for c in &index.call_sites {
            add(
                "Call",
                &format!(
                    "{} calls {}",
                    c.enclosing.as_deref().unwrap_or("module"),
                    c.callee
                ),
                &c.file,
                c.line,
                None,
            );
        }
        for i in &index.imports {
            add("Import", &i.target, &i.file, 0, None);
        }
        if let Some(a) = analysis {
            for (i, v) in a.variables.iter().enumerate() {
                add("Value", &v.name, &v.file, v.decl_line, Some(i));
            }
        }
    }
    if let Some(inv) = signals {
        for s in &inv.signals {
            add(s.kind, &s.name, &index.files[s.file].path, s.line, None);
        }
    }
    hits.into_iter().collect()
}

struct Results {
    endpoints: Vec<repowalk_core::features::Endpoint>,
    inventory: Option<Arc<Inventory>>,
    hits: Vec<Hit>,
    query: String,
}

#[derive(Default)]
pub struct Finder {
    schema: schema::Browser,
    features: features::Browser,
    step: usize,
    filter: JourneyFilter,
    sequence: bool,
    pub open: bool,
    query: String,
    results: Option<Results>,
    error: Option<String>,
    pending: Option<mpsc::Receiver<Result<Results, String>>>,
    cancel: Option<Arc<()>>,
    journey: Option<super::journey::Journey>,
    trace: Option<(usize, Vec<usize>)>,
    reverse: bool,
    trace_history: Vec<usize>,
    transfers: Option<super::lineage::Lineage>,
    loading_transfers: Option<mpsc::Receiver<super::lineage::Lineage>>,
}
impl Finder {
    pub(crate) fn trace_local(
        &mut self,
        a: &Analysis,
        path: &str,
        line: usize,
        column: usize,
        name: &str,
        row: &str,
    ) -> bool {
        let mut sites = a.uses.iter().filter(|u| {
            u.file == path
                && u.line == line
                && u.col == column
                && u.complete_snippet() == Some(row.trim())
        });
        let Some(site) = sites.next().filter(|_| sites.next().is_none()) else {
            return false;
        };
        let mut matches = a
            .variables
            .iter()
            .enumerate()
            .filter(|(_, v)| v.id == site.target && v.file == path && v.name == name);
        let Some((i, _)) = matches.next().filter(|_| matches.next().is_none()) else {
            return false;
        };
        self.results = None;
        self.pending = None;
        self.cancel = None;
        self.trace_binding(a, i);
        true
    }
    pub(super) fn trace_binding(&mut self, analysis: &Analysis, id: usize) {
        self.start(&analysis.variables[id].name);
        self.error = None;
        self.trace = Some(trace_steps(analysis, id));
    }

    pub fn features(&mut self) {
        self.start("");
        self.features.active = true;
        self.features.scan = true;
    }
    pub fn start(&mut self, q: &str) {
        self.features.active = false;
        self.schema = Default::default();
        self.features.scan = false;
        self.open = true;
        self.query = q.into();
        self.trace = None;
        self.trace_history.clear();
        self.reverse = false;
        self.journey = None;
    }
}

enum Action {
    Source(String, usize),
    Map(usize, Intent),
    Tour,
    Changes(bool),
}

fn target(c: &super::Catalog, hit: &Hit) -> Option<usize> {
    let &file = c.ids.get(&hit.file)?;
    if hit.kind != "Symbol" {
        return Some(file);
    }
    let id = *c.ids.get(&format!("{}:{}", hit.file, hit.line))?;
    let node = &c.nodes[id];
    (matches!(node.kind, super::Kind::Symbol(_)) && node.label == hit.name && c.file(id) == file)
        .then_some(id)
}

fn trace_steps(a: &Analysis, i: usize) -> (usize, Vec<usize>) {
    let v = &a.variables[i];
    let mut steps: Vec<_> = a
        .uses
        .iter()
        .enumerate()
        .filter_map(|(j, u)| (u.target == v.id && u.file == v.file).then_some(j))
        .collect();
    steps.sort_by_key(|&j| (a.uses[j].line, a.uses[j].col));
    (i, steps)
}

fn show_transfers(
    ui: &mut egui::Ui,
    graph: &super::lineage::Lineage,
    a: &Analysis,
    i: usize,
    action: &mut Option<Action>,
) -> Option<usize> {
    use super::lineage::Transfer;
    let mut next = None;
    let links = graph.links.get(&i).map(Vec::as_slice).unwrap_or_default();
    ui.strong("Possible value transfers");
    let endpoints = graph.storage.get(&i).map(Vec::as_slice).unwrap_or_default();
    if !endpoints.is_empty() {
        ScrollArea::vertical()
            .id_salt(("storage", i))
            .max_height(70.)
            .show_rows(ui, t::row_height(), endpoints.len(), |ui, range| {
                for e in &endpoints[range] {
                    let direction = if e.write { "Write to" } else { "Read from" };
                    if ui
                        .link(format!("{direction} {}  ·  L{}", e.store, e.line))
                        .clicked()
                    {
                        *action = Some(Action::Source(a.variables[i].file.clone(), e.line));
                    }
                }
            });
        ui.weak("Same file, API and key only. Lifetime, execution order and runtime values are unknown.");
    }
    if links.is_empty() {
        ui.weak("No supported transfer found here.");
    }
    if graph.limited {
        ui.colored_label(
            t::warning(),
            "Partial results · 25,000 statements or transfers reached.",
        );
    }
    ScrollArea::vertical()
        .id_salt(("transfer", i))
        .max_height(164.)
        .auto_shrink([false, true])
        .show_rows(ui, t::row_height(), links.len(), |ui, range| {
            for link in &links[range] {
                let (direction, other) = if link.from == i {
                    ("To", link.to)
                } else {
                    ("From", link.from)
                };
                let v = &a.variables[other];
                let source = &a.variables[link.from];
                let mut place = &source.file;
                let label = match link.kind {
                    Transfer::Calculation => "Calculation".to_string(),
                    Transfer::Storage(_) => "Storage".to_string(),
                    Transfer::Assignment => "Assignment".to_string(),
                    Transfer::Argument(pos) => format!("Argument {pos}"),
                    Transfer::Return(_) => {
                        place = &a.variables[link.to].file;
                        "Return".into()
                    }
                };
                ui.horizontal(|ui| {
                    ui.colored_label(t::info(), label);
                    if let Some(conf) = link.confidence {
                        ui.weak(format!("{conf:?}"));
                    }
                    if let Transfer::Return(line) = link.kind {
                        if ui
                            .link(format!("L{line}"))
                            .on_hover_text(format!("Return in {}", source.file))
                            .clicked()
                        {
                            *action = Some(Action::Source(source.file.clone(), line));
                        }
                        ui.weak("to");
                    }
                    if ui
                        .link(format!("L{}", link.site))
                        .on_hover_text(place)
                        .clicked()
                    {
                        *action = Some(Action::Source(place.clone(), link.site));
                    }
                    if let Transfer::Storage(read) = link.kind {
                        ui.weak("to");
                        if ui.link(format!("L{read}")).clicked() {
                            *action = Some(Action::Source(place.clone(), read));
                        }
                    }
                    let text = format!("{direction} {}    ·    {}:{}", v.name, v.file, v.decl_line);
                    if ui
                        .add(egui::Button::new(&text).truncate())
                        .on_hover_text(format!("Trace {text}"))
                        .clicked()
                    {
                        next = Some(other);
                    }
                });
            }
        });
    ui.weak("Python and JS/TS only. Branches, nested calls, dynamic keys and unresolved targets can leave gaps.");
    next
}

#[derive(Default, Copy, Clone, PartialEq)]
struct JourneyFilter {
    depth: super::workspace::Depth,
    route: Option<usize>,
    assumption: Option<(usize, bool)>,
}

fn show_journey(
    ui: &mut egui::Ui,
    j: &super::journey::Journey,
    (cursor, filter): (&mut usize, &mut JourneyFilter),
    sequence: &mut bool,
    recording: recorded::Comparison<'_>,
    idx: &Index,
    action: &mut Option<Action>,
) -> bool {
    ui.separator();
    let mut back = false;
    ui.horizontal_wrapped(|ui| {
        ui.heading(&j.path);
        ui.label(format!(
            "Requests {} · Possible routes {}",
            j.requests, j.routes
        ));
        back = ui.button("Back to results").clicked();
    });
    use super::workspace::Depth;
    match filter.depth {
        Depth::Understand => {
            ui.weak("These are clues from the code. A request asks for a URL. A route decides which code may answer. Select a step to open its source.");
        }
        Depth::Develop => {
            ui.weak("Matched by literal path. Method counts describe source sites. Deployment boundaries and runtime order remain unknown.");
        }
        Depth::Inspect => {
            let gaps = j.steps.iter().filter(|s| s.role == "Gap").count();
            let calls = j.steps.iter().filter(|s| s.edge.is_some()).count();
            ui.weak(format!("All alternatives · {calls} linked calls · {gaps} unresolved steps. Matched by literal path. Host and runtime dispatch are unverified."));
        }
    }
    let previous = (*cursor, *sequence, *filter);
    let focus = &mut filter.route;
    let mut visible: Vec<_> = (0..j.steps.len()).collect();
    if !j.steps.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(sequence, false, "Evidence list");
            ui.selectable_value(sequence, true, "Possible sequence");
        });
        if *sequence {
            recording.show(ui, j, cursor);
        }
        *cursor = (*cursor).min(j.steps.len() - 1);
        if j.routes > 1 {
            let routes: Vec<_> = visible
                .iter()
                .copied()
                .filter(|&i| j.steps[i].role == "Route")
                .collect();
            let active = routes.partition_point(|&i| i <= *cursor).checked_sub(1);
            if let Some(k) = active.filter(|_| focus.is_some()) {
                // A recorded event may select an alternative outside the focused view.
                *focus = Some(routes[k]);
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Next route alternative").clicked() {
                    *cursor = routes[active.map_or(0, |k| (k + 1) % routes.len())];
                    if focus.is_some() {
                        *focus = Some(*cursor);
                    }
                }
                let title = focus.map_or_else(
                    || "All routes".to_owned(),
                    |i| {
                        format!(
                            "Only {}:{}",
                            idx.files[j.steps[i].file].path, j.steps[i].line
                        )
                    },
                );
                egui::ComboBox::from_label("Registration")
                    .selected_text(title)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(focus, None, "All routes");
                        for &i in &routes {
                            let step = &j.steps[i];
                            let label = format!(
                                "{} · {}:{}",
                                step.detail, idx.files[step.file].path, step.line
                            );
                            if ui.selectable_value(focus, Some(i), label).clicked() {
                                *cursor = i;
                            }
                        }
                    });
                if let Some(&start) = focus.as_ref() {
                    let end = routes
                        .iter()
                        .copied()
                        .find(|&i| i > start)
                        .unwrap_or(j.steps.len());
                    visible.retain(|&i| i < routes[0] || (start..end).contains(&i));
                    ui.weak("All requests · one possible registration");
                }
            });
        }
        if previous.2.route != *focus {
            filter.assumption = None;
        }
        if let Some((choice, assume)) = filter.assumption {
            let decision = &j.steps[choice];
            let arms = decision.branches.unwrap();
            let mut end = choice + 1;
            while end < j.steps.len() && j.steps[end].depth >= decision.depth {
                end += 1;
            }
            let excluded = |i: usize| {
                let step = &j.steps[i];
                (choice + 1..end).contains(&i)
                    && step.file == decision.file
                    && step.depth == decision.depth
                    && step.line != decision.line
                    && arms.excludes(step.line, assume)
            };
            if excluded(*cursor) {
                filter.assumption = None;
            } else {
                let before = visible.len();
                visible.retain(|&i| !excluded(i));
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "{}:{} assumed {assume} · {} local steps hidden",
                        idx.files[decision.file].path,
                        decision.line,
                        before - visible.len()
                    ));
                    if ui.button("Clear assumption").clicked() {
                        filter.assumption = None;
                    }
                });
            }
        }
        let row = visible
            .binary_search(cursor)
            .expect("selected step is visible");
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(row > 0, egui::Button::new("Previous step"))
                .clicked()
            {
                *cursor = visible[row - 1];
            }
            if ui
                .add_enabled(row + 1 < visible.len(), egui::Button::new("Next step"))
                .clicked()
            {
                *cursor = visible[row + 1];
            }
            let controls = [
                ("Decision", "Next decision"),
                ("Exception", "Next exception"),
                ("Handler boundary", "Next catch"),
                ("Success response", "Next success response"),
                ("Error response", "Next error response"),
            ];
            for (role, label) in controls {
                let next = visible[row + 1..]
                    .iter()
                    .copied()
                    .find(|&i| j.steps[i].role == role);
                if let Some(i) = next.filter(|_| ui.button(label).clicked()) {
                    *cursor = i;
                }
            }
            ui.strong(format!(
                "Evidence {} of {}",
                visible.partition_point(|i| i <= cursor),
                visible.len()
            ));
        });
        // Keep the source link on its own line. A link split across the end
        // and start of two control rows has a non-clickable center.
        let step = &j.steps[*cursor];
        let path = &idx.files[step.file].path;
        if ui
            .link(format!("{} · {path}:{}", step.role, step.line))
            .clicked()
        {
            *action = Some(Action::Source(path.clone(), step.line));
        }
        ui.colored_label(t::accent(), &step.detail);
        if let Some(edge) = step.edge.and_then(|id| idx.edges.get(id)) {
            ui.collapsing("Call details", |ui| {
                ui.label(format!("Caller · {}", edge.caller));
                ui.label(format!("Target · {} · {:?}", edge.callee, edge.confidence));
                if let Some(symbol) = idx.symbols.iter().find(|s| s.id == edge.callee) {
                    if ui
                        .link(format!(
                            "Open definition · {}:{}",
                            symbol.file, symbol.start_line
                        ))
                        .clicked()
                    {
                        *action = Some(Action::Source(symbol.file.clone(), symbol.start_line));
                    }
                }
                ui.weak("A static link does not prove dispatch. Verify the receiver in Code.");
            });
        }
        if matches!(step.role, "Success response" | "Error response") {
            ui.weak("Literal HTTP status in a response call. The request may take another path.");
        }
        if step.role == "Decision" {
            if step.branches.is_some() {
                ui.horizontal_wrapped(|ui| {
                    for (label, value) in [("Assume true", true), ("Assume false", false)] {
                        if ui.button(label).clicked() {
                            filter.assumption = Some((*cursor, value));
                        }
                    }
                });
                ui.weak("Filters one local branch. Shared lines and downstream functions remain possible.");
            } else {
                ui.weak("Open Code to inspect this condition.");
            }
        } else if step.role == "Exception" {
            ui.weak("This exception may be caught. It does not establish a failed request.");
        }
    }
    if j.routes == 0 {
        ui.colored_label(
            t::warning(),
            "No matching literal route. Check dynamic routing and other services.",
        );
    }
    if j.limited {
        ui.weak("Showing up to four call levels and 160 steps.");
    }
    let reveal = previous != (*cursor, *sequence, *filter);
    if *sequence {
        sequence::show(ui, j, cursor, reveal, &visible);
        return back;
    }
    let mut scroll = ScrollArea::vertical().id_salt(("journey", &j.path));
    if reveal {
        scroll = scroll.vertical_scroll_offset(
            visible.partition_point(|i| i < cursor).saturating_sub(3) as f32
                * (t::row_height() + ui.spacing().item_spacing.y),
        );
    }
    scroll
        .auto_shrink([false, true])
        .max_height(390.)
        .show_rows(ui, t::row_height(), visible.len(), |ui, range| {
            for &i in &visible[range] {
                let step = &j.steps[i];
                ui.horizontal(|ui| {
                    ui.add_space(step.depth as f32 * 14.);
                    let ink = match step.role {
                        "Gap" => t::warning(),
                        "Handler" | "Storage" | "Query" => t::success(),
                        "Route" | "Request" | "UI event" => t::info(),
                        _ => t::text_secondary(),
                    };
                    ui.colored_label(ink, step.role);
                    let path = &idx.files[step.file].path;
                    let label = format!("{}    ·    {path}:{}", step.detail, step.line);
                    if ui
                        .add(
                            egui::Button::new(&label)
                                .frame(false)
                                .selected(i == *cursor)
                                .truncate(),
                        )
                        .on_hover_text(&label)
                        .clicked()
                    {
                        *cursor = i;
                        *action = Some(Action::Source(path.clone(), step.line));
                    }
                });
            }
        });
    back
}

pub fn window(ctx: &egui::Context, app: &mut App) {
    let Some(idx) = app.index.clone() else {
        return;
    };
    let f = &mut app.atlas.finder;
    if !f.open {
        return;
    }
    let mut action = None;
    let mut open = true;
    let mut request = std::mem::take(&mut f.features.scan).then_some(true);
    let analysis = app.analysis.clone();
    let c = &app.atlas.catalog;
    if let Some(rx) = &f.pending {
        match rx.try_recv() {
            Ok(data) => {
                f.pending = None;
                match data {
                    Ok(results) => f.results = Some(results),
                    Err(e) => f.error = Some(e),
                }
            }
            Err(mpsc::TryRecvError::Empty) => (),
            Err(_) => {
                f.pending = None;
                f.error = Some("Search worker stopped".into());
            }
        }
    }
    if let Some(rx) = &f.loading_transfers {
        match rx.try_recv() {
            Ok(graph) => {
                f.transfers = Some(graph);
                f.loading_transfers = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                f.loading_transfers = None;
                f.error = Some("Value trace worker stopped".into());
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
    if f.transfers.is_none() && f.loading_transfers.is_none() && f.error.is_none() {
        if let (Some((i, _)), Some(a)) = (&f.trace, &analysis) {
            if super::lineage::supported(&a.variables[*i].file) {
                let (tx, rx) = mpsc::channel();
                f.loading_transfers = Some(rx);
                let (catalog, idx, a, ctx) = (c.clone(), idx.clone(), a.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(super::lineage::Lineage::build(&catalog, &idx, &a));
                    ctx.request_repaint();
                });
            }
        }
    }
    egui::Window::new("Find evidence").default_width(730.).open(&mut open).vscroll(true).show(ctx,|ui|{
        if let Some(root)=app.repo.as_deref(){if f.schema.show(ui,root,&mut action){return;}}
        ui.weak("Search the index or ask a local question. Scan disk to include UI events, API routes, requests, settings, flags, models and queries.");
        ui.horizontal_wrapped(|ui|{
            let field=ui.add(egui::TextEdit::singleline(&mut f.query).desired_width(320.).hint_text("Name, path or Who calls checkout?"));
            if ui.button("Find").clicked() || (field.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter))){f.features.active=false;request=Some(false);}
            if ui.button("Scan disk and find").on_hover_text("Read supported source files up to 2 MiB each. An empty query lists just the scan. No code is executed.").clicked(){request=Some(true);}
            if f.pending.is_some(){
                ui.spinner();
                if ui.button("Cancel").clicked(){f.pending=None;f.cancel=None;}
            }
        });
        ui.collapsing("Example questions · offline",|ui|{
            ui.weak("Choose an example, edit the name and select Find. No model is contacted.");
            ui.horizontal_wrapped(|ui|{
                for question in ["Who calls checkout?", "What does checkout call?", "What if I remove checkout?", "Why does checkout exist?", "Where does postage come from?", "What happens when I click checkout?", "How does authentication work?", "What changed today?", "Where should I start?"]{
                    if ui.small_button(question).clicked(){f.query=question.into();}
                }
            });
        });
        if let Some(e)=&f.error{ui.colored_label(t::warning(),e);}
        if let Some(inv)=f.results.as_ref().and_then(|r|r.inventory.as_ref()){
            ui.weak(format!("{} files scanned · {} skipped · {} inferred references{} · disk may differ from the index",inv.scanned,inv.skipped,inv.signals.len(),if inv.truncated{" (limit reached)"}else{""}));
        }
        if let Some(j)=&f.journey{
            f.filter.depth=app.workspace.depth();
            let recording = recorded::Comparison { head: c.head.as_deref(), trace: app.atlas.runtime.overlay.as_ref(), previous:app.atlas.runtime.previous.as_ref() };
            let back=show_journey(ui,j,(&mut f.step,&mut f.filter),&mut f.sequence,recording,&idx,&mut action);
            if back{f.journey=None;}
            return;
        }
        if let Some(results)=&f.results{
            if let Some(inv)=&results.inventory{
                ui.toggle_value(&mut f.features.active,"Group by feature");
                if f.features.active{
                    if let Some(path)=f.features.show(ui,&results.endpoints,app.workspace.feature_groups(),inv,&idx,&mut action){
                        f.step=0; f.filter=Default::default();
                        f.journey=Some(super::journey::Journey::build(&path,c,&idx,inv));
                    }
                    return;
                }
            }
        }
        if let (Some((i,steps)),Some(a))=(&f.trace,analysis.as_ref()){
            let mut back=false;
            let mut prior=None;
            let v=&a.variables[*i];
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                ui.heading(format!("{}   ·   {:?}",v.name,v.kind));
                ui.toggle_value(&mut f.reverse,"Reverse order");
                if !f.trace_history.is_empty() && ui.button("Previous value").clicked(){prior=f.trace_history.pop();}
                if f.results.is_some(){
                    if ui.button("Back to results").clicked(){back=true;}
                }else if ui.button("Close trace").clicked(){f.open=false;}
            });
            ui.weak("Indexed references in source order. Execution order and dynamic storage are unknown.");
            if ui.link(format!("Declaration   {}:{}",v.file,v.decl_line)).clicked(){action=Some(Action::Source(v.file.clone(),v.decl_line));}
            let mut next=None;
            if super::lineage::supported(&v.file) {
                if let Some(graph)=&f.transfers{ next=show_transfers(ui,graph,a,*i,&mut action); }
                else if f.loading_transfers.is_some(){ui.spinner();}
            }
            ui.strong("References");
            if steps.is_empty(){ui.weak("No resolved uses found for this binding.");}
            ScrollArea::vertical().id_salt(("steps",i,f.reverse)).max_height(310.).show_rows(ui,t::row_height(),steps.len(),|ui,range|{
                for j in range{
                    let u=&a.uses[steps[if f.reverse{steps.len()-1-j}else{j}]];
                    let label=format!("L{}   {:?}    {}",u.line,u.kind,u.snippet);
                    if ui.add(egui::Button::new(label).truncate()).on_hover_text(&u.snippet).clicked(){action=Some(Action::Source(u.file.clone(),u.line));}
                }
            });
            if back { f.trace=None;f.trace_history.clear(); }
            else if let Some(other)=prior{f.trace=Some(trace_steps(a,other));}
            else if let Some(other)=next {
                if f.trace_history.len()==100{f.trace_history.remove(0);}
                f.trace_history.push(*i);
                f.trace=Some(trace_steps(a,other));
            }
            return;
        }
        let Some(results)=&f.results else{return;};
        ui.strong(format!("Results for “{}”   ·   {}{}",results.query,results.hits.len(),if results.hits.len()==300 {" (limit reached)"}else{""}));
        let (intent,term)=Intent::parse(&results.query);
        ui.weak(intent.hint());
        if results.hits.is_empty() {
            if intent!=Intent::Search {
                ui.label(format!("No matching evidence for “{term}”. Check the name or path."));
                if ui.button("Search this term instead").clicked(){f.query=term.into();request=Some(false);}
            }
            return;
        }
        ScrollArea::vertical().max_height(380.).id_salt(("found",&results.query)).show_rows(ui,t::row_height(),results.hits.len(),|ui,range|{
            for hit in &results.hits[range] {
                ui.horizontal(|ui|{
                    if let Some(id)=target(c,hit){
                        let (label,mode)=match intent{
                            Intent::Callers=>("Used by",intent),
                            Intent::Dependencies=>("Uses",intent),
                            Intent::Purpose=>("Summary",intent),
                            Intent::Impact=>("Impact",intent),
                            _=>("Map",Intent::Search),
                        };
                        if ui.small_button(label).clicked(){action=Some(Action::Map(id,mode));}
                        if mode!=Intent::Impact && ui.small_button("Impact").clicked(){action=Some(Action::Map(id,Intent::Impact));}
                    }
                    if let Some(inv)=results.inventory.as_ref().filter(|_|matches!(hit.kind,"Route"|"Request")){
                        if ui.small_button("Follow").on_hover_text("Match request paths, handlers and static calls").clicked(){
                            f.step=0; f.filter=Default::default(); f.journey=Some(super::journey::Journey::build(&hit.name,c,&idx,inv));
                        }
                    }
                    if let (Some(i),Some(a))=(hit.variable,analysis.as_ref()){
                        if ui.small_button("Trace").clicked(){
                            f.reverse=intent==Intent::Origin;
                            f.trace=Some(trace_steps(a,i));
                        }
                    }
                    ui.colored_label(t::info(),hit.kind);
                    let line=if hit.line==0{String::new()}else{format!(":{}",hit.line)};
                    let label=format!("{}    ·    {}{line}",hit.name,hit.file);
                    if ui.add(egui::Button::new(&label).truncate().frame(false)).on_hover_text(&label).clicked(){action=Some(Action::Source(hit.file.clone(),hit.line));}
                });
            }
        });
    });
    if request.is_some() {
        match Intent::parse(&f.query).0 {
            Intent::Today => action = Some(Action::Changes(true)),
            Intent::Changes => action = Some(Action::Changes(false)),
            Intent::Tour => action = Some(Action::Tour),
            _ => {}
        }
    }
    f.open = f.open && open && action.is_none();
    if !f.open {
        f.pending = None;
        f.cancel = None;
        request = None;
    }
    if let (Some(scan), Some(root)) = (request, app.repo.clone()) {
        f.trace = None;
        f.journey = None;
        f.error = None;
        let (tx, rx) = mpsc::channel();
        f.pending = Some(rx);
        let token = Arc::downgrade(f.cancel.insert(Arc::new(())));
        let query = f.query.clone();
        let inventory = f.results.as_ref().and_then(|r| r.inventory.clone());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let inventory = if scan {
                    Some(Arc::new(
                        discover::scan(&root, &idx, || token.upgrade().is_none())
                            .map_err(|e| e.to_string())?,
                    ))
                } else {
                    inventory
                };
                let hits = search(&idx, analysis.as_deref(), inventory.as_deref(), &query);
                let endpoints = inventory
                    .as_deref()
                    .map(repowalk_core::features::candidates)
                    .unwrap_or_default();
                Ok(Results {
                    endpoints,
                    inventory,
                    hits,
                    query,
                })
            })();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    match action {
        Some(Action::Tour) => super::workspace::start_tour(app),
        Some(Action::Changes(today)) => {
            app.workspace.page = super::workspace::Page::Changes;
            if today {
                app.workspace.review.open_history(true);
            }
        }
        Some(Action::Map(id, intent)) => {
            super::workspace::jump(app, id);
            app.atlas.filter = Default::default();
            app.atlas.section = match intent {
                Intent::Impact
                    if matches!(app.atlas.catalog.nodes[id].kind, super::Kind::Symbol(_)) =>
                {
                    5
                }
                Intent::Impact => 4,
                Intent::Callers => 1,
                Intent::Dependencies => 2,
                Intent::Purpose => {
                    app.workspace.inspector = true;
                    app.workspace.preview.summary();
                    0
                }
                _ => 0,
            };
        }
        Some(Action::Source(path, line)) => {
            app.select(Selection::File(path));
            app.set_mode(Mode::Text);
            app.jump_line = (line > 0).then_some(line);
        }
        None => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::model::{CallSite, FileEntry};
    #[test]
    fn questions_resolve_only_indexed_definitions() {
        let root =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
        let idx = repowalk_core::pipeline::build_index(&root, &|_| {}).unwrap();
        let c = super::super::Catalog::build(&idx);
        let sym = &idx.symbols[0];
        let q = format!("Who calls {}?", sym.name);
        let found = search(&idx, None, None, &q);
        assert!(found.iter().any(|h| target(&c, h) == Some(c.ids[&sym.id])));
        assert!(search(&idx, None, None, "What if I remove imaginaryMissingName?").is_empty());
        let mut bad = found.into_iter().find(|h| h.kind == "Symbol").unwrap();
        bad.name = "not a real name".into();
        assert!(target(&c, &bad).is_none());
    }

    #[test]
    fn reader_trace_requires_an_exact_unique_indexed_use() {
        let mut a = Analysis::default();
        let src = "def total(price):\n    return price + price\n";
        repowalk_core::analyze::analyze(
            "a.py",
            repowalk_core::analyze::Lang::Python,
            src,
            &[],
            &mut a,
        );
        let mut f = Finder::default();
        let line = "    return price + price";
        assert!(
            f.trace_local(&a, "a.py", 2, 20, "price", line),
            "{:?}",
            a.uses
        );
        assert!(!f.trace_local(&a, "a.py", 2, 19, "price", line));
        assert!(!f.trace_local(&a, "a.py", 2, 20, "price", "return price"));
        a.variables.extend(a.variables.clone());
        assert!(!f.trace_local(&a, "a.py", 2, 20, "price", line));
    }
    #[test]
    fn evidence_search_ranks_by_name_and_links_scanned_sites() {
        let mut idx = Index::new(".");
        for path in ["src/checkout.ts", "checkout", "api.py"] {
            idx.files.push(FileEntry {
                path: path.into(),
                lang: "typescript".into(),
                mtime: 0,
                lines: 10,
                is_entrypoint: false,
            });
        }
        idx.call_sites.push(CallSite {
            file: "api.py".into(),
            line: 9,
            callee: "checkout".into(),
            enclosing: Some("run".into()),
        });
        let mut inv = Inventory::default();
        inv.signals.push(discover::Signal {
            branches: None,
            callbacks: vec![],
            kind: "Route",
            name: "app.post  /checkout".into(),
            file: 2,
            line: 3,
        });
        let found = search(&idx, None, Some(&inv), "CHECKOUT");
        assert_eq!(found[0].name, "checkout");
        assert_eq!(found.len(), 4);
        let signal = &search(&idx, None, Some(&inv), "")[0];
        assert_eq!((&*signal.file, signal.line), ("api.py", 3));
        assert_eq!(search(&idx, None, None, "calls checkout")[0].line, 9);
    }
}
