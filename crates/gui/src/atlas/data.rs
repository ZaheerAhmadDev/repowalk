//! Immutable navigation index. Edges and symbols stay in the shared Index.
//! Node 0 is the repository. All other nodes have exactly one parent.
use repowalk_core::{
    flow::CallerLookup,
    model::{Confidence, EdgeKind, Index},
};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Folder,
    File(usize),
    Symbol(usize),
}
pub struct Node {
    pub key: String,
    pub label: String,
    pub parent: usize,
    pub kind: Kind,
    pub children: Vec<usize>,
    incident: Vec<usize>,
    pub lines: usize,
}

#[derive(Default)]
pub struct Catalog {
    pub head: Option<String>,
    pub guide: super::guide::Guide,
    pub boundaries: Vec<super::guide::Boundary>,
    pub hubs: Vec<(usize, (usize, usize))>,
    pub nodes: Vec<Node>,
    pub ids: HashMap<String, usize>,
    groups: Vec<usize>,
    ends: Vec<(Option<usize>, Option<usize>)>,
    pub start: usize,
    pub largest: Vec<usize>,
    pub tour: Vec<repowalk_core::tour::TourItem>,
    // Reverse lookup by file ordinal. Auxiliary files may be outside the tour.
    tour_positions: Vec<Option<usize>>,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Filter {
    pub kind: Option<EdgeKind>,
    pub exact: bool,
    pub grouped: bool,
}

#[derive(Default)]
pub struct View {
    // (incoming, neighbor) -> representative source edge and observed hits
    pub links: HashMap<(bool, usize), (usize, usize)>,
    pub incoming: Vec<(usize, usize)>,
    pub outgoing: Vec<(usize, usize)>,
    pub evidence: Vec<usize>,
    pub incomplete: usize,
    pub observed: Vec<usize>,
    pub exact: usize,
}

impl Catalog {
    fn insert(&mut self, key: &str, label: &str, parent: usize, kind: Kind, lines: usize) -> usize {
        let id = self.nodes.len();
        self.ids.entry(key.to_owned()).or_insert(id);
        self.nodes.push(Node {
            key: key.into(),
            label: label.into(),
            parent,
            kind,
            lines,
            children: vec![],
            incident: vec![],
        });
        if id != 0 {
            self.nodes[parent].children.push(id);
        }
        id
    }

    pub fn build(idx: &Index) -> Self {
        let mut c = Self::default();
        c.insert("", "Repository", 0, Kind::Folder, 0);
        for (i, f) in idx.files.iter().enumerate() {
            let mut parent = 0;
            c.nodes[0].lines += f.lines;
            for (end, _) in f.path.match_indices('/') {
                let key = &f.path[..end];
                parent = c.ids.get(key).copied().unwrap_or_else(|| {
                    c.insert(
                        key,
                        key.rsplit('/').next().unwrap(),
                        parent,
                        Kind::Folder,
                        0,
                    )
                });
                c.nodes[parent].lines += f.lines;
            }
            c.insert(
                &f.path,
                f.path.rsplit('/').next().unwrap(),
                parent,
                Kind::File(i),
                f.lines,
            );
        }
        for (i, s) in idx.symbols.iter().enumerate() {
            if let Some(&file) = c.ids.get(&s.file) {
                c.insert(
                    &s.id,
                    &s.name,
                    file,
                    Kind::Symbol(i),
                    s.end_line.saturating_sub(s.start_line) + 1,
                );
            }
        }
        let lookup = CallerLookup::new(idx);
        for (i, e) in idx.edges.iter().enumerate() {
            let raw = match e.kind {
                EdgeKind::Call => lookup.owner(&e.caller, e.line).map_or(&e.caller, |s| &s.id),
                EdgeKind::Import => &e.caller,
            };
            let mut a = c
                .ids
                .get(raw)
                .copied()
                .filter(|&id| c.nodes[id].kind != Kind::Folder);
            // Pipeline appends one call edge per call site before imports.
            // Duplicate names may hide the symbol owner, but the site still
            // identifies the file. Check alignment before relying on it.
            if e.kind == EdgeKind::Call {
                if let Some(site) = idx.call_sites.get(i).filter(|s| {
                    s.line == e.line && s.enclosing.as_ref().unwrap_or(&s.file) == &e.caller
                }) {
                    if let Some(&file) = c.ids.get(&site.file) {
                        if a.is_none_or(|id| c.file(id) != file) {
                            a = Some(file);
                        }
                    }
                }
            }
            let b = match e.confidence {
                Confidence::Exact | Confidence::NameOnly => c.ids.get(&e.callee).copied(),
                _ => None,
            };
            c.ends.push((a, b));
            for mut id in [a, b].into_iter().flatten() {
                while id != 0 {
                    let n = &mut c.nodes[id];
                    if n.incident.last() == Some(&i) {
                        break;
                    }
                    n.incident.push(i);
                    id = n.parent;
                }
            }
        }
        // Derive component traffic and incoming file links once per snapshot.
        // Only pairs with two known endpoints are eligible for summaries.
        let groups = super::guide::groups(&mut c, idx);
        let mut counts = BTreeMap::new();
        let mut hubs = BTreeMap::new();
        for (i, &(a, b)) in c.ends.iter().enumerate() {
            let (Some(a), Some(b)) = (a, b) else { continue };
            if c.file(a) != c.file(b) {
                let hit = hubs.entry(c.file(b)).or_insert((0usize, 0usize));
                hit.0 += 1;
                if idx.edges[i].confidence == Confidence::Exact {
                    hit.1 += 1;
                }
            }
            if groups[a] != groups[b] {
                let from = groups[a];
                let to = groups[b];
                let group = counts.entry((from, to)).or_insert(super::guide::Boundary {
                    from,
                    to,
                    links: 0,
                    exact: 0,
                    edge: i,
                });
                group.links += 1;
                if idx.edges[i].confidence == Confidence::Exact {
                    if group.exact == 0 {
                        group.edge = i;
                    }
                    group.exact += 1;
                }
            }
        }
        c.groups = groups;
        c.hubs = hubs.into_iter().collect();
        c.hubs.sort_by_key(|&(id, (total, exact))| {
            (
                std::cmp::Reverse(exact),
                std::cmp::Reverse(total),
                &c.nodes[id].key,
            )
        });
        c.hubs.truncate(6);
        c.boundaries = counts.into_values().collect();
        c.boundaries
            .sort_by_key(|b| (std::cmp::Reverse(b.links), b.from, b.to));
        c.largest = c.nodes[0].children.clone();
        c.largest
            .sort_by_key(|&id| (std::cmp::Reverse(c.nodes[id].lines), &c.nodes[id].key));
        c.largest.truncate(6);
        drop(lookup);
        c.tour = repowalk_core::tour::tour(idx, idx.files.len());
        c.tour_positions.resize(idx.files.len(), None);
        for (step, item) in c.tour.iter().enumerate() {
            if let Kind::File(i) = c.nodes[c.ids[&item.path]].kind {
                c.tour_positions[i] = Some(step);
            }
        }
        c.start = c
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(id, n)| {
                let Kind::File(i) = n.kind else { return None };
                let f = &idx.files[i];
                Some((
                    repowalk_core::walk::is_auxiliary_path(&f.path),
                    repowalk_core::analyze::Lang::from_walk(&f.lang).is_none(),
                    !f.is_entrypoint,
                    std::cmp::Reverse(
                        n.incident
                            .iter()
                            .filter(|&&i| matches!(c.ends[i], (Some(_), Some(_))))
                            .count(),
                    ),
                    &n.key,
                    id,
                ))
            })
            .min()
            .map_or(0, |x| x.5);
        c
    }

    pub fn tour_position(&self, path: &str) -> Option<usize> {
        let Kind::File(i) = self.nodes[*self.ids.get(path)?].kind else {
            return None;
        };
        self.tour_positions[i]
    }

    pub fn file(&self, id: usize) -> usize {
        if matches!(self.nodes[id].kind, Kind::Symbol(_)) {
            self.nodes[id].parent
        } else {
            id
        }
    }

    pub fn location(&self, idx: &Index, i: usize) -> Option<(&str, Option<usize>)> {
        self.ends[i].0.map(|id| {
            (
                self.nodes[self.file(id)].key.as_str(),
                (idx.edges[i].line > 0).then_some(idx.edges[i].line),
            )
        })
    }

    /// Resolved and incomplete calls with a known owner. Never fall back to
    /// another file's function of the same name when following a handler.
    pub fn calls_from<'a>(
        &'a self,
        idx: &'a Index,
        id: usize,
    ) -> impl Iterator<Item = (usize, Option<usize>)> + 'a {
        self.nodes[id].incident.iter().filter_map(move |&i| {
            let (from, to) = self.ends[i];
            (from == Some(id) && idx.edges[i].kind == EdgeKind::Call).then_some((i, to))
        })
    }

    // Built on file or filter changes only. Count inbound sites, not distinct callers.
    pub fn call_markers(&self, idx: &Index, file: usize, filter: Filter) -> HashMap<usize, usize> {
        let mut markers = HashMap::new();
        if filter.kind == Some(EdgeKind::Import) {
            return markers;
        }
        for &i in &self.nodes[file].incident {
            let e = &idx.edges[i];
            let (Some(_), Some(to)) = self.ends[i] else {
                continue;
            };
            if e.kind != EdgeKind::Call
                || (filter.exact && e.confidence != Confidence::Exact)
                || self.file(to) != file
            {
                continue;
            }
            if let Kind::Symbol(s) = self.nodes[to].kind {
                *markers.entry(idx.symbols[s].start_line).or_default() += 1;
            }
        }
        markers
    }

    pub(crate) fn incoming_calls<'a>(
        &'a self,
        idx: &'a Index,
        id: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        self.nodes[id]
            .incident
            .iter()
            .copied()
            .filter(move |&i| self.ends[i].1 == Some(id) && idx.edges[i].kind == EdgeKind::Call)
    }
    pub fn resolved(&self, i: usize) -> bool {
        matches!(self.ends[i], (Some(_), Some(_)))
    }
    #[cfg(test)]
    pub fn view(&self, idx: &Index, id: usize, filter: Filter) -> View {
        self.with_trace(idx, id, filter, None)
    }
    pub fn with_trace(
        &self,
        idx: &Index,
        id: usize,
        filter: Filter,
        overlay: Option<&repowalk_core::trace::Overlay>,
    ) -> View {
        let n = &self.nodes[id];
        let mut v = View::default();
        let mut incoming = BTreeMap::new();
        let mut outgoing = BTreeMap::new();
        let inside = |mut other: usize| {
            while other != 0 && other != id {
                other = self.nodes[other].parent;
            }
            other == id
        };
        for &i in &n.incident {
            let e = &idx.edges[i];
            if filter.kind.is_some_and(|k| k != e.kind)
                || (filter.exact && e.confidence != Confidence::Exact)
            {
                continue;
            }
            let (a, b) = self.ends[i];
            if a.is_none() || b.is_none() {
                if filter.exact {
                    continue;
                }
                v.incomplete += 1;
            }
            v.evidence.push(i);
            if overlay.is_some_and(|o| o.counts.contains_key(&i)) {
                v.observed.push(i);
            }
            v.exact += usize::from(e.confidence == Confidence::Exact && a.is_some() && b.is_some());
            let (Some(a), Some(b)) = (a, b) else { continue };
            let target = |other: usize| {
                // Keep local relationships granular. Only collapse neighbors
                // across a manifest or top-level folder boundary.
                if filter.grouped && self.groups[id] != self.groups[other] {
                    self.groups[other]
                } else if matches!(n.kind, Kind::Symbol(_)) {
                    other
                } else {
                    self.file(other)
                }
            };
            let (inbound, key) = match (inside(a), inside(b)) {
                (true, false) => (false, target(b)),
                (false, true) => (true, target(a)),
                (true, true) if matches!(n.kind, Kind::File(_)) && b != id => (false, b),
                _ => continue,
            };
            let counts = if inbound {
                &mut incoming
            } else {
                &mut outgoing
            };
            *counts.entry(key).or_default() += 1;
            let link = v.links.entry((inbound, key)).or_insert((i, 0));
            if let Some(&hits) = overlay.and_then(|o| o.counts.get(&i)) {
                if link.1 == 0 {
                    link.0 = i;
                }
                link.1 += hits;
            }
        }
        let rank = |counts: BTreeMap<usize, usize>| {
            let mut nodes: Vec<_> = counts.into_iter().collect();
            nodes.sort_by_key(|&(id, count)| (std::cmp::Reverse(count), &self.nodes[id].key));
            nodes
        };
        v.incoming = rank(incoming);
        v.outgoing = rank(outgoing);
        v
    }
}

#[derive(Default)]
pub struct Impact {
    pub root: usize,
    pub rows: Vec<(usize, usize)>,
    pub tests: usize,
    pub test_rows: Vec<(usize, usize)>,
    // dependent -> one shortest step towards root and its evidence edge.
    via: HashMap<usize, (usize, usize)>,
    pub path: Vec<(usize, usize, usize)>,
}

impl Impact {
    pub fn explain(&mut self, mut id: usize) {
        self.path.clear();
        while let Some(&(next, edge)) = self.via.get(&id) {
            self.path.push((id, next, edge));
            id = next;
        }
    }
}

pub use repowalk_core::walk::test_path;

impl Catalog {
    /// Reverse breadth-first traversal. A symbol change never expands to
    /// unrelated siblings, even if the file containing it has many imports.
    pub fn impact(&self, idx: &Index, root: usize, filter: Filter) -> Impact {
        use std::collections::{HashSet, VecDeque};
        let project = |id| {
            if matches!(self.nodes[root].kind, Kind::Symbol(_)) {
                id
            } else {
                self.file(id)
            }
        };
        let mut pending = VecDeque::from([(root, 0)]);
        let mut result = Impact {
            root,
            ..Default::default()
        };
        let mut tests = HashSet::new();
        while let Some((focus, depth)) = pending.pop_front() {
            for &i in &self.nodes[focus].incident {
                let e = &idx.edges[i];
                let (Some(a), Some(b)) = self.ends[i] else {
                    continue;
                };
                if project(b) != focus
                    || filter.kind.is_some_and(|k| k != e.kind)
                    || (filter.exact && e.confidence != Confidence::Exact)
                {
                    continue;
                }
                let other = project(a);
                if other == root || result.via.contains_key(&other) {
                    continue;
                }
                result.via.insert(other, (focus, i));
                pending.push_back((other, depth + 1));
                result.rows.push((other, depth + 1));
                let file = self.file(other);
                if test_path(&self.nodes[file].key) {
                    tests.insert(file);
                }
            }
        }
        result.tests = tests.len();
        result
            .rows
            .sort_by_key(|&(key, depth)| (depth, &self.nodes[key].key));
        if !tests.is_empty() {
            result.test_rows = result
                .rows
                .iter()
                .copied()
                .filter(|&(node, _)| tests.contains(&self.file(node)))
                .collect();
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::model::{Edge, FileEntry, Symbol, SymbolKind};

    fn chain(len: usize) -> Index {
        let mut idx = Index::new("example");
        for i in 0..len {
            let path = format!("src/{i}.rs");
            idx.files.push(FileEntry {
                path: path.clone(),
                lang: "rust".into(),
                lines: 5,
                mtime: 0,
                is_entrypoint: i == 0,
            });
            idx.symbols.push(Symbol {
                id: format!("{path}:1"),
                name: format!("f{i}"),
                kind: SymbolKind::Function,
                signature: String::new(),
                doc: String::new(),
                start_line: 1,
                end_line: 5,
                container: None,
                file: path,
            });
            idx.edges.push(Edge {
                caller: format!("f{i}"),
                callee: format!("src/{}.rs:1", (i + 1) % len),
                line: 2,
                kind: EdgeKind::Call,
                confidence: if i == 0 {
                    Confidence::NameOnly
                } else {
                    Confidence::Exact
                },
            });
        }
        idx
    }

    #[test]
    fn markers_observations_and_inferred_tests_are_independent() {
        let mut idx = chain(3);
        idx.files[0].path = "tests/test_order.rs".into();
        idx.symbols[0].file = idx.files[0].path.clone();
        idx.symbols[0].id = "tests/test_order.rs:1".into();
        let c = Catalog::build(&idx);
        let file = c.ids["src/1.rs"];
        let f = Filter::default();
        assert_eq!(c.call_markers(&idx, file, f)[&1], 1);
        assert!(c
            .call_markers(&idx, file, Filter { exact: true, ..f })
            .is_empty());
        assert_eq!(
            c.impact(&idx, file, f).test_rows,
            [(c.ids["tests/test_order.rs"], 1)]
        );
        assert!(c.view(&idx, file, f).observed.is_empty());
        let overlay = repowalk_core::trace::Overlay {
            events: vec![],
            run: "local".into(),
            test: None,
            revision: "demo".into(),
            counts: HashMap::from([(1, 3)]),
            unmatched: 0,
        };
        assert_eq!(c.with_trace(&idx, file, f, Some(&overlay)).observed, [1]);
    }

    #[test]
    fn cycle_and_confidence() {
        let idx = chain(3);
        let c = Catalog::build(&idx);
        let id = c.ids["src/2.rs"];
        assert_eq!(c.start, c.ids["src/0.rs"]);
        assert_eq!(
            c.impact(&idx, id, Filter::default()).rows,
            vec![(c.ids["src/1.rs"], 1), (c.start, 2)]
        );
        let exact = Filter {
            exact: true,
            kind: None,
            grouped: false,
        };
        assert_eq!(c.impact(&idx, id, exact).rows.len(), 1);
        assert_eq!(c.view(&idx, c.start, exact).outgoing.len(), 0);
        assert_eq!(c.location(&idx, 0), Some(("src/0.rs", Some(2))));
        assert_eq!(
            c.view(&idx, c.ids["src"], Filter::default()).evidence.len(),
            3
        );
    }

    #[test]
    fn removal_witness_stops_at_root_and_excludes_siblings() {
        let mut idx = chain(3);
        let mut sibling = idx.symbols[2].clone();
        sibling.name = "unused".into();
        sibling.id = "src/2.rs:6".into();
        sibling.start_line = 6;
        sibling.end_line = 8;
        idx.symbols.push(sibling);
        let c = Catalog::build(&idx);
        let mut impact = c.impact(&idx, c.ids["src/2.rs:1"], Filter::default());
        assert_eq!(impact.rows.len(), 2);
        impact.explain(c.ids["src/0.rs:1"]);
        assert_eq!(
            impact.path.iter().map(|step| step.2).collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert!(c
            .impact(&idx, c.ids["src/2.rs:6"], Filter::default())
            .rows
            .is_empty());
        idx.symbols.pop();
        idx.symbols.pop();
        let c = Catalog::build(&idx);
        assert!(c
            .impact(&idx, c.ids["src/2.rs"], Filter::default())
            .rows
            .is_empty());
        assert!(test_path("pkg/tests/main.rs") && test_path("a.spec.ts"));
        assert!(!test_path("contest/main.rs"));
    }

    #[test]
    fn ambiguous_caller_never_becomes_a_source() {
        let mut idx = chain(3);
        idx.symbols[2].name = "f1".into();
        let c = Catalog::build(&idx);
        assert_eq!(c.location(&idx, 1), None);
        let v = c.view(&idx, c.ids["src/2.rs:1"], Filter::default());
        assert_eq!(v.incomplete, 1);
        assert!(v.incoming.is_empty());
    }

    #[test]
    fn large_index_preserves_all_neighbors_and_ranking() {
        let mut idx = chain(10000);
        for e in &mut idx.edges {
            e.callee = "src/0.rs:1".into();
        }
        let c = Catalog::build(&idx);
        let v = c.view(&idx, c.start, Filter::default());
        assert_eq!(v.incoming.len(), 9999);
        assert_eq!(c.nodes[v.incoming[0].0].key, "src/1.rs");
        assert_eq!(c.tour.len(), 10000);
        assert_eq!(c.nodes[c.ids["src"]].lines, 50000);
    }
}
