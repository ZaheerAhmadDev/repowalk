//! Indexed shortcuts between structural levels. The list paints visible rows
//! only. No source reads or project-wide scans in the render loop.
use super::{t, Catalog, Index, Kind};
use eframe::egui::{self, ScrollArea, Ui};
use repowalk_core::{analysis::Analysis, model::SymbolKind};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Details {
    members: HashMap<usize, Vec<usize>>,
    variables: HashMap<usize, Vec<usize>>,
    control: HashSet<usize>,
}

pub enum Choice {
    Node(usize),
    Trace(usize),
    Control,
    Source,
}

impl Details {
    pub fn build(c: &Catalog, idx: &Index, a: &Analysis) -> Self {
        let mut d = Self::default();
        let mut owners = HashMap::new();
        for (i, s) in idx.symbols.iter().enumerate() {
            if !matches!(
                s.kind,
                SymbolKind::Class | SymbolKind::Struct | SymbolKind::Trait | SymbolKind::Enum
            ) {
                continue;
            }
            if let Some(&node) = c
                .ids
                .get(&s.id)
                .filter(|&&n| c.nodes[n].kind == Kind::Symbol(i))
            {
                owners
                    .entry((&s.file, &s.name))
                    .and_modify(|v| *v = None)
                    .or_insert(Some(node));
            }
        }
        // Some language frontends emit method names in the type artifact
        // and ordinary functions in the symbol list. Require uniqueness in
        // both directions before presenting a same-file shortcut.
        let mut method_owners = HashMap::new();
        for t in &a.types {
            let Some(&Some(owner)) = owners.get(&(&t.file, &t.name)) else {
                continue;
            };
            for name in &t.methods {
                method_owners
                    .entry((&t.file, name))
                    .and_modify(|v| *v = None)
                    .or_insert(Some(owner));
            }
        }
        let mut matches = HashMap::new();
        for s in &idx.symbols {
            let key = (&s.file, &s.name);
            if method_owners.contains_key(&key) {
                *matches.entry(key).or_insert(0usize) += 1;
            }
        }
        for (i, s) in idx.symbols.iter().enumerate() {
            let key = (&s.file, &s.name);
            let candidate = if let Some(container) = s.container.as_ref() {
                owners.get(&(&s.file, container))
            } else if matches.get(&key) == Some(&1)
                && matches!(s.kind, SymbolKind::Function | SymbolKind::Method)
            {
                method_owners.get(&key)
            } else {
                None
            };
            let Some(&Some(owner)) = candidate else {
                continue;
            };
            if let Some(&child) = c
                .ids
                .get(&s.id)
                .filter(|&&n| n != owner && c.nodes[n].kind == Kind::Symbol(i))
            {
                d.members.entry(owner).or_default().push(child);
            }
        }
        for (i, v) in a.variables.iter().enumerate() {
            let owner = if v.enclosing.is_empty() {
                &v.file
            } else {
                &v.enclosing
            };
            if let Some(&id) = c
                .ids
                .get(owner)
                .filter(|&&n| c.nodes[c.file(n)].key == v.file)
            {
                d.variables.entry(id).or_default().push(i);
            }
        }
        d.control
            .extend(a.cfgs.iter().filter_map(|f| c.ids.get(&f.symbol).copied()));
        d
    }

    pub fn show(
        &self,
        ui: &mut Ui,
        c: &Catalog,
        idx: &Index,
        a: Option<&Analysis>,
        id: usize,
    ) -> Option<Choice> {
        let n = &c.nodes[id];
        let children = self.members.get(&id).unwrap_or(&n.children);
        let vars = self
            .variables
            .get(&id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut choice = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("Inside {}", n.label));
            if !children.is_empty() {
                ui.weak(format!("{} items", children.len()));
            }
            if !vars.is_empty() {
                ui.weak(format!("{} variables", vars.len()));
            }
            if self.control.contains(&id) && ui.button("Control flow").clicked() {
                choice = Some(Choice::Control);
            }
            if n.kind != Kind::Folder && ui.button("View code").clicked() {
                choice = Some(Choice::Source);
            }
        });
        let rows = children.len() + vars.len();
        ScrollArea::vertical()
            .id_salt(("inside", id))
            .max_height((ui.available_height() * 0.36).clamp(60., 230.))
            .auto_shrink([false, true])
            .show_rows(ui, t::row_height(), rows, |ui, range| {
                for row in range {
                    let (label, action) = if let Some(&child) = children.get(row) {
                        let node = &c.nodes[child];
                        let detail = match node.kind {
                            Kind::Symbol(i) if self.members.contains_key(&id) => {
                                format!("Method · L{}", idx.symbols[i].start_line)
                            }
                            Kind::Symbol(i) => format!(
                                "{:?} · L{}",
                                idx.symbols[i].kind, idx.symbols[i].start_line
                            ),
                            Kind::Folder => format!("Folder · {} items", node.children.len()),
                            Kind::File(i) => {
                                format!("{} · {} lines", idx.files[i].lang, node.lines)
                            }
                        };
                        (
                            format!("{}    ·    {detail}", node.label),
                            Choice::Node(child),
                        )
                    } else {
                        let v = vars[row - children.len()];
                        let Some(binding) = a.and_then(|a| a.variables.get(v)) else {
                            continue;
                        };
                        (
                            format!(
                                "Trace {}    ·    {:?} · L{}",
                                binding.name, binding.kind, binding.decl_line
                            ),
                            Choice::Trace(v),
                        )
                    };
                    if ui
                        .add_sized(
                            [ui.available_width(), t::row_height()],
                            egui::Button::new(&label).truncate(),
                        )
                        .on_hover_text(label)
                        .clicked()
                    {
                        choice = Some(action);
                    }
                }
            });
        choice
    }
}
