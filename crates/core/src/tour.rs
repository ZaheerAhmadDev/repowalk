//! Reading-order tour (plan §7.2): topological layers of import DAG,
//! score = fan_in + 0.8*entrypoint + 0.5*docs - 0.3*depth, SCCs collapsed.
//! OWNER: RSK-7.
use crate::model::{Confidence, EdgeKind, Index, Symbol};
use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TourItem {
    pub path: String,
    pub why: String, // docstring first sentence, else "fn {name} — called by N, calls M"
}

/// Top `limit` items in recommended reading order (deterministic).
pub fn tour(idx: &Index, limit: usize) -> Vec<TourItem> {
    if limit == 0 {
        return Vec::new();
    }
    // Default reading order is production code: drop vendored, fixture,
    // example, and test trees. If that leaves nothing (a repo that *is* a test
    // suite or a vendor bundle), fall back to every file so the tour is never
    // empty.
    let paths = tour_paths(idx, true);
    let paths = if paths.is_empty() {
        tour_paths(idx, false)
    } else {
        paths
    };
    if paths.is_empty() {
        return Vec::new();
    }

    let mut node_of: BTreeMap<&str, petgraph::graph::NodeIndex> = BTreeMap::new();
    let mut graph = DiGraph::<(), ()>::new();
    for p in &paths {
        node_of.insert(p.as_str(), graph.add_node(()));
    }

    // Import DAG: importer -> imported, deduped, file-level nodes only.
    let mut dag: BTreeSet<(petgraph::graph::NodeIndex, petgraph::graph::NodeIndex)> =
        BTreeSet::new();
    for e in &idx.edges {
        if e.kind == EdgeKind::Import {
            if let (Some(&a), Some(&b)) = (
                node_of.get(e.caller.as_str()),
                node_of.get(e.callee.as_str()),
            ) {
                if a != b {
                    dag.insert((a, b));
                }
            }
        }
    }
    for im in &idx.imports {
        if let (Some(&a), Some(&b)) = (
            node_of.get(im.file.as_str()),
            node_of.get(im.target.as_str()),
        ) {
            if a != b {
                dag.insert((a, b));
            }
        }
    }
    for &(a, b) in &dag {
        graph.add_edge(a, b, ());
    }

    let n = paths.len();
    let mut fan_in = vec![0usize; n];
    let mut fan_out = vec![0usize; n];
    for &(a, b) in &dag {
        fan_in[b.index()] += 1;
        fan_out[a.index()] += 1;
    }

    // Collapse SCCs, then layer the condensed DAG with Kahn waves.
    let mut sccs = tarjan_scc(&graph);
    for c in &mut sccs {
        c.sort();
    }
    sccs.sort_by_key(|c| c[0].index());
    let mut comp_of = vec![0usize; n];
    for (ci, c) in sccs.iter().enumerate() {
        for &m in c {
            comp_of[m.index()] = ci;
        }
    }
    let ncomp = sccs.len();
    let mut cedges: BTreeSet<(usize, usize)> = BTreeSet::new();
    for &(a, b) in &dag {
        let (ca, cb) = (comp_of[a.index()], comp_of[b.index()]);
        if ca != cb {
            cedges.insert((ca, cb));
        }
    }
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); ncomp];
    let mut indeg = vec![0usize; ncomp];
    for &(ca, cb) in &cedges {
        succ[ca].push(cb);
        indeg[cb] += 1;
    }
    let mut depth = vec![0usize; ncomp];
    let mut wave: Vec<_> = (0..ncomp).filter(|&i| indeg[i] == 0).collect();
    let mut layer_idx = 0;
    while !wave.is_empty() {
        let mut next = Vec::new();
        for c in wave {
            depth[c] = layer_idx;
            for &target in &succ[c] {
                indeg[target] -= 1;
                if indeg[target] == 0 {
                    next.push(target);
                }
            }
        }
        wave = next;
        layer_idx += 1;
    }

    let mut has_docs = vec![false; n];
    for s in &idx.symbols {
        if !s.doc.trim().is_empty() {
            if let Some(&m) = node_of.get(s.file.as_str()) {
                has_docs[m.index()] = true;
            }
        }
    }
    let mut entry = vec![false; n];
    for f in &idx.files {
        if f.is_entrypoint {
            if let Some(&m) = node_of.get(f.path.as_str()) {
                entry[m.index()] = true;
            }
        }
    }
    let mut score = vec![0f64; n];
    for m in 0..n {
        score[m] =
            fan_in[m] as f64 + 0.8 * (entry[m] as u8) as f64 + 0.5 * (has_docs[m] as u8) as f64
                - 0.3 * depth[comp_of[m]] as f64;
    }

    let mut waves: Vec<Vec<usize>> = vec![Vec::new(); layer_idx];
    for (c, d) in depth.iter().enumerate() {
        waves[*d].push(c);
    }

    let reasons = Reasons::new(idx);
    let mut out: Vec<TourItem> = Vec::new();
    'emit: for wave in waves.iter() {
        let mut comps = wave.clone();
        comps.sort_by(|&a, &b| {
            let sa = sccs[a]
                .iter()
                .map(|m| score[m.index()])
                .fold(f64::MIN, f64::max);
            let sb = sccs[b]
                .iter()
                .map(|m| score[m.index()])
                .fold(f64::MIN, f64::max);
            sb.partial_cmp(&sa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| paths[sccs[a][0].index()].cmp(&paths[sccs[b][0].index()]))
        });
        for &c in &comps {
            let mut members: Vec<usize> = sccs[c].iter().map(|m| m.index()).collect();
            members.sort_by(|&a, &b| {
                score[b]
                    .partial_cmp(&score[a])
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| paths[a].cmp(&paths[b]))
            });
            for m in members {
                if out.len() >= limit {
                    break 'emit;
                }
                out.push(TourItem {
                    path: paths[m].clone(),
                    why: reasons.why_line(&paths[m], fan_in[m], fan_out[m]),
                });
            }
        }
    }
    out
}

/// All indexed file paths as a sorted set, optionally excluding auxiliary trees
/// (fixtures/vendor/examples/tests). Deterministic: a `BTreeSet` orders them.
fn tour_paths(idx: &Index, exclude_auxiliary: bool) -> Vec<String> {
    idx.files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|p| !exclude_auxiliary || !crate::walk::is_auxiliary_path(p))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(String::from)
        .collect()
}

/// Prepare evidence once, including for the full-length tour used by Read.
/// The first documented symbol wins, then the first declaration in source order.
#[derive(Default)]
struct Reasons<'a> {
    first: BTreeMap<&'a str, &'a Symbol>,
    callers: BTreeMap<&'a str, BTreeSet<&'a str>>,
    calls: BTreeMap<&'a str, BTreeSet<&'a str>>,
}
impl<'a> Reasons<'a> {
    fn new(idx: &'a Index) -> Self {
        let mut r = Self::default();
        let rank = |s: &'a Symbol| (s.doc.trim().is_empty(), s.start_line, s.id.as_str());
        for s in &idx.symbols {
            let first = r.first.entry(&s.file).or_insert(s);
            if rank(s) < rank(first) {
                *first = s;
            }
        }
        let lookup = crate::flow::CallerLookup::new(idx);
        for e in &idx.edges {
            if e.kind != EdgeKind::Call || e.confidence == Confidence::Unresolved {
                continue;
            }
            r.callers.entry(&e.callee).or_default().insert(&e.caller);
            if let Some(owner) = lookup.owner(&e.caller, e.line) {
                r.calls.entry(&owner.id).or_default().insert(&e.callee);
            }
        }
        r
    }

    fn why_line(&self, path: &str, fan_in: usize, fan_out: usize) -> String {
        if let Some(s) = self.first.get(path) {
            if !s.doc.trim().is_empty() {
                return first_sentence(&s.doc);
            }
            let callers = self.callers.get(s.id.as_str()).map_or(0, BTreeSet::len);
            let calls = self.calls.get(s.id.as_str()).map_or(0, BTreeSet::len);
            return format!("fn {} — called by {}, calls {}", s.name, callers, calls);
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        let stem = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name);
        format!("fn {} — called by {}, calls {}", stem, fan_in, fan_out)
    }
}

fn first_sentence(doc: &str) -> String {
    let flat = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    match flat.find(". ") {
        Some(i) => flat[..=i].to_string(),
        None => flat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Edge, FileEntry, Import, SymbolKind};

    fn file(path: &str, entrypoint: bool) -> FileEntry {
        FileEntry {
            path: path.into(),
            lang: "rust".into(),
            lines: 10,
            mtime: 0,
            is_entrypoint: entrypoint,
        }
    }

    fn symbol(file: &str, line: usize, name: &str, doc: &str) -> Symbol {
        Symbol {
            id: format!("{}:{}", file, line),
            name: name.into(),
            kind: SymbolKind::Function,
            signature: format!("fn {}()", name),
            doc: doc.into(),
            start_line: line,
            end_line: line + 1,
            container: None,
            file: file.into(),
        }
    }

    fn import_edge(caller: &str, callee: &str) -> Edge {
        Edge {
            caller: caller.into(),
            callee: callee.into(),
            line: 1,
            kind: EdgeKind::Import,
            confidence: Confidence::Exact,
        }
    }

    fn call_edge(caller: &str, callee: &str) -> Edge {
        Edge {
            caller: caller.into(),
            callee: callee.into(),
            line: 1,
            kind: EdgeKind::Call,
            confidence: Confidence::Exact,
        }
    }

    fn diamond_index() -> Index {
        let mut idx = Index::new("/repo");
        idx.files = vec![
            file("src/a.rs", false),
            file("src/b.rs", false),
            file("src/c.rs", false),
            file("src/main.rs", true),
            file("src/z.rs", false),
        ];
        idx.symbols = vec![
            symbol("src/main.rs", 1, "main", ""),
            symbol(
                "src/a.rs",
                1,
                "load_config",
                "Reads the config. Then parses it.",
            ),
            symbol("src/b.rs", 1, "helper", ""),
        ];
        idx.edges = vec![
            import_edge("src/main.rs", "src/a.rs"),
            import_edge("src/main.rs", "src/b.rs"),
            import_edge("src/a.rs", "src/c.rs"),
            call_edge("src/main.rs:1", "src/a.rs:1"),
            call_edge("src/main.rs:1", "src/b.rs:1"),
        ];
        idx
    }

    fn cycle_index() -> Index {
        let mut idx = Index::new("/repo");
        idx.files = vec![
            file("src/main.rs", true),
            file("src/x.rs", false),
            file("src/y.rs", false),
        ];
        idx.symbols = vec![
            symbol("src/main.rs", 1, "main", ""),
            symbol("src/x.rs", 1, "xcycle", ""),
            symbol("src/y.rs", 1, "ycycle", ""),
        ];
        idx.imports = vec![
            Import {
                file: "src/main.rs".into(),
                target: "src/x.rs".into(),
            },
            Import {
                file: "src/x.rs".into(),
                target: "src/y.rs".into(),
            },
            Import {
                file: "src/y.rs".into(),
                target: "src/x.rs".into(),
            },
            Import {
                file: "src/x.rs".into(),
                target: "crate::nowhere".into(),
            },
        ];
        idx
    }

    #[test]
    fn layers_entrypoint_first_deterministic() {
        let idx = diamond_index();
        let paths: Vec<String> = tour(&idx, 10).iter().map(|t| t.path.clone()).collect();
        assert_eq!(
            paths,
            vec![
                "src/main.rs",
                "src/z.rs",
                "src/a.rs",
                "src/b.rs",
                "src/c.rs"
            ]
        );
        assert_eq!(paths[0], "src/main.rs");

        let again: Vec<String> = tour(&idx, 10).iter().map(|t| t.path.clone()).collect();
        assert_eq!(paths, again);
    }

    #[test]
    fn why_lines_doc_or_callers() {
        let idx = diamond_index();
        let items = tour(&idx, 10);
        let why = |p: &str| {
            items
                .iter()
                .find(|t| t.path == p)
                .map(|t| t.why.clone())
                .unwrap()
        };
        assert_eq!(why("src/a.rs"), "Reads the config.");
        assert_eq!(why("src/main.rs"), "fn main — called by 0, calls 2");
        assert_eq!(why("src/b.rs"), "fn helper — called by 1, calls 0");
        assert_eq!(why("src/z.rs"), "fn z — called by 0, calls 0");
        assert_eq!(why("src/c.rs"), "fn c — called by 1, calls 0");
    }

    #[test]
    fn cycle_collapsed_and_unresolvable_import_ignored() {
        let idx = cycle_index();
        let items = tour(&idx, 10);
        let paths: Vec<String> = items.iter().map(|t| t.path.clone()).collect();
        assert_eq!(paths, vec!["src/main.rs", "src/x.rs", "src/y.rs"]);
    }

    #[test]
    fn limit_and_empty_index() {
        let idx = diamond_index();
        let top: Vec<String> = tour(&idx, 2).iter().map(|t| t.path.clone()).collect();
        assert_eq!(top, vec!["src/main.rs", "src/z.rs"]);
        assert!(tour(&idx, 0).is_empty());

        let empty = Index::new("/repo");
        assert!(tour(&empty, 10).is_empty());
    }

    #[test]
    fn why_line_counts_a_call_whose_caller_is_the_function_name() {
        let mut idx = diamond_index();
        idx.edges.retain(|e| e.kind != crate::model::EdgeKind::Call);
        idx.edges.push(call_edge("main", "src/b.rs:1"));
        let why = tour(&idx, 10)
            .into_iter()
            .find(|item| item.path == "src/main.rs")
            .unwrap()
            .why;
        assert!(
            why.contains("calls 1"),
            "name-keyed caller still belongs to main: {why}"
        );
    }

    #[test]
    fn auxiliary_trees_are_not_in_the_default_tour() {
        let mut idx = diamond_index();
        idx.files.push(file("fixtures/sample/a.rs", true));
        idx.files.push(file("vendor/dep/lib.rs", true));
        idx.symbols.push(symbol("fixtures/sample/a.rs", 1, "a", ""));
        idx.symbols.push(symbol("vendor/dep/lib.rs", 1, "dep", ""));
        let paths: Vec<String> = tour(&idx, 20).iter().map(|t| t.path.clone()).collect();
        assert!(!paths.iter().any(|p| p.starts_with("fixtures/")));
        assert!(!paths.iter().any(|p| p.starts_with("vendor/")));
        assert!(paths.contains(&"src/main.rs".to_string()));
    }

    #[test]
    fn an_all_auxiliary_repo_still_gets_a_tour() {
        let mut idx = Index::new("/repo");
        idx.files = vec![file("tests/a.rs", false), file("tests/b.rs", false)];
        let paths: Vec<String> = tour(&idx, 10).iter().map(|t| t.path.clone()).collect();
        assert_eq!(paths, vec!["tests/a.rs", "tests/b.rs"]);
    }
}
