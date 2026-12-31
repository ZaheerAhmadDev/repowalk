//! The same pinned context is available over any destination. No reindex or
//! navigation happens simply because the user opens the inspector.
use super::{egui, t, App, Depth, Kind, Mode};
use crate::app::Selection;

fn selected(app: &App) -> Option<(usize, usize)> {
    let c = &app.atlas.catalog;
    let idx = app.index.as_ref()?;
    if matches!(app.mode, Mode::Text | Mode::Read) {
        if let Some(path) = &app.open_file {
            if let Some(&file) = c.ids.get(path) {
                let position = &app.reader.position;
                let line = position
                    .anchor
                    .as_ref()
                    .filter(|a| &a.path == path)
                    .map_or(1, |_| position.line.max(1));
                let id = c.nodes[file]
                    .children
                    .iter()
                    .copied()
                    .filter(|&i| {
                        let Kind::Symbol(s) = c.nodes[i].kind else {
                            return false;
                        };
                        let sym = &idx.symbols[s];
                        (sym.start_line..=sym.end_line).contains(&line)
                    })
                    .min_by_key(|&i| c.nodes[i].lines)
                    .unwrap_or(file);
                return Some((id, line));
            }
        }
    }
    let shared = app
        .selection
        .as_ref()
        .and_then(|s| match s {
            Selection::File(k) | Selection::Symbol(k) => c.ids.get(k),
        })
        .copied();
    let id = if app.mode == Mode::Atlas {
        app.atlas.current
    } else {
        shared.unwrap_or(app.atlas.current)
    };
    let id = if c.nodes.get(id)?.kind == Kind::Folder {
        c.start
    } else {
        id
    };
    match c.nodes.get(id)?.kind {
        Kind::Symbol(s) => Some((id, idx.symbols[s].start_line)),
        Kind::File(_) => Some((id, 1)),
        Kind::Folder => None,
    }
}

pub fn window(ctx: &egui::Context, app: &mut App) {
    if !app.workspace.show_selection {
        return;
    }
    let Some(idx) = app.index.clone() else { return };
    let c = app.atlas.catalog.clone();
    let mut open = true;
    let mut source = None;
    let mut map = None;
    egui::Window::new("Selection inspector").open(&mut open).default_width(345.).default_height(410.).vscroll(true).show(ctx,|ui|{
        let Some((id,line))=selected(app) else{ui.weak("Select an indexed file or symbol to inspect it.");return};
        let n=&c.nodes[id];
        let path=&c.nodes[c.file(id)].key;
        let depth=app.workspace.depth();
        ui.heading(&n.label);
        ui.weak(format!("{path}:{line} · indexed selection"));
        if app.dirty_edits.contains(path){ui.colored_label(t::warning(),"Unsaved edits may differ from the index.");}
        if let Some((key,pinned_line))=&app.workspace.pinned_selection{
            if let Some(&other)=c.ids.get(key){
                let pinned=&c.nodes[other];
                egui::Frame::group(ui.style()).show(ui,|ui|{
                    ui.strong(format!("Pinned · {}",pinned.label));
                    let file=&c.nodes[c.file(other)].key;
                    if ui.link(format!("{file}:{pinned_line}")).clicked(){source=Some((file.clone(),*pinned_line));}
                    if id!=other {
                        ui.label(format!("Lines · {} pinned / {} current",pinned.lines,n.lines));
                        if matches!((pinned.kind,n.kind),(Kind::Symbol(_),Kind::Symbol(_))){
                            ui.label(format!("Incoming call sites · {} pinned / {} current",c.incoming_calls(&idx,other).count(),c.incoming_calls(&idx,id).count()));
                        }
                    }
                });
            }
        }
        ui.horizontal_wrapped(|ui|{
            if ui.button("Open in Code").clicked(){source=Some((path.clone(),line));}
            if ui.button("Reveal in Atlas").clicked(){map=Some(id);}
            if ui.button("Copy location").clicked(){ui.ctx().copy_text(format!("{path}:{line}"));}
            if let (Some(root),Some(head))=(&app.repo,&c.head){
                if ui.button("Copy GitHub link").on_hover_text("Compare this file with the indexed commit and copy a link to origin. No network request.").clicked(){
                    match repowalk_core::changes::selection_link(root,head,path,line,app.editor_buffers.get(path).map(String::as_str)){
                        Ok(url)=>{ui.ctx().copy_text(url);app.status="GitHub line link copied. The commit must exist on origin.".into();}
                        Err(e)=>app.error=Some(e.to_string()),
                    }
                }
            }
            if app.workspace.pinned_selection.is_some(){
                if ui.button("Unpin selection").clicked(){app.workspace.pinned_selection=None;}
            }else if ui.button("Pin selection").clicked(){app.workspace.pinned_selection=Some((n.key.clone(),line));}
            if ui.button("Find references").clicked(){app.atlas.finder.start(&n.label);}
        });
        ui.separator();
        match n.kind{
            Kind::Symbol(s)=>{
                let symbol=&idx.symbols[s];
                let callers=c.incoming_calls(&idx,id).count();
                let outgoing=c.calls_from(&idx,id).count();
                ui.label(format!("This definition spans {} lines. The index links {callers} calls to it and finds {outgoing} calls inside it.",n.lines));
                if depth!=Depth::Understand{ui.monospace(symbol.signature.chars().take(280).collect::<String>());}
                if !symbol.doc.is_empty(){ui.label(symbol.doc.chars().take(480).collect::<String>());}
                ui.weak("Static call candidates. Inspect the source to verify each link.");
                for (title,edges) in [("Called from",c.incoming_calls(&idx,id).take(20).collect::<Vec<_>>()),("Calls inside",c.calls_from(&idx,id).take(20).map(|(i,_)|i).collect())]{
                    if edges.is_empty(){continue}
                    ui.strong(title);
                    for edge in edges{
                        if let Some((file,Some(at)))=c.location(&idx,edge){
                            let confidence=idx.edges[edge].confidence;
                            if ui.link(format!("{file}:{at} · {confidence:?}")).clicked(){source=Some((file.into(),at));}
                            if depth==Depth::Inspect{ui.monospace(&idx.edges[edge].callee);}
                        }
                    }
                }
                if callers>20||outgoing>20 {ui.weak("First 20 sites per direction.");}
            }
            Kind::File(i)=>{
                ui.label(format!("{} · {} lines · {} definitions",idx.files[i].lang,n.lines,n.children.len()));
                for &child in n.children.iter().take(50){
                    if let Kind::Symbol(s)=c.nodes[child].kind{
                        let sym=&idx.symbols[s];
                        if ui.link(format!("{} · L{}",sym.name,sym.start_line)).clicked(){source=Some((path.clone(),sym.start_line));}
                    }
                }
            }
            Kind::Folder=>{}
        }
    });
    app.workspace.show_selection = open;
    if let Some((path, line)) = source {
        app.select(Selection::File(path));
        app.set_mode(Mode::Text);
        app.jump_line = Some(line);
    }
    if let Some(id) = map {
        super::jump(app, id);
    }
}
