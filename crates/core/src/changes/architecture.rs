//! A bounded, read-only comparison of two independent project graphs.
//! Parse local blobs in memory. Never check out a revision or run a build.
use super::{command, git, source, Comparison, Target, LIMIT};
use crate::{
    model::{Confidence, FileEntry, Index, SymbolKind},
    pipeline, resolve, walk,
};
use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::Stdio,
};

const MAX_FILES: usize = 20_000;
const MAX_BYTES: usize = 128 << 20;

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub exact: usize,
    pub inferred: usize,
    pub first_call: Option<usize>,
}
impl Evidence {
    /// Counts describe a single file pair, not a runtime call chain.
    pub fn summary(&self) -> String {
        format!("{} exact, {} inferred", self.exact, self.inferred)
    }
}

#[derive(Debug)]
pub struct Relation {
    pub from: String,
    pub to: String,
    pub before: Option<Evidence>,
    pub after: Option<Evidence>,
    pub status: char,
}
#[derive(Default, Debug)]
pub struct Report {
    pub links: Vec<Relation>,
    /// Sorted union including isolated files. Edges refer to links in this report.
    pub nodes: BTreeMap<String, FileNode>,
    pub cycles: Vec<Vec<String>>,
    pub lost: Vec<(String, String, usize)>,
    /// First former caller for each lost definition, in matching order.
    pub former: Vec<(String, usize, Confidence)>,
    via: BTreeMap<String, usize>,
    pub affected: Vec<(String, String, usize)>,
    pub files: [usize; 2],
    pub gaps: [usize; 2],
}

#[derive(Debug)]
pub struct FileNode {
    pub status: char,
    pub incoming: Vec<usize>,
    pub outgoing: Vec<usize>,
}
type Files = BTreeMap<String, String>;
type Pair = (String, String);
#[derive(Default)]
struct Snapshot {
    paths: BTreeSet<String>,
    gaps: usize,
    links: BTreeMap<Pair, Evidence>,
    definitions: BTreeMap<Pair, Option<(usize, usize)>>,
    first_caller: BTreeMap<Pair, (String, usize, Confidence)>,
    starts: BTreeSet<String>,
    cycles: BTreeSet<Vec<String>>,
}

fn eligible(path: &str) -> bool {
    !path.split('/').any(|p| {
        matches!(
            p,
            ".git" | ".repowalk" | "node_modules" | "target" | ".venv"
        )
    }) && matches!(
        walk::lang_of(Path::new(path)).as_str(),
        "rust" | "go" | "python" | "javascript" | "typescript"
    )
}

// Git emits paths relative to the opened directory. Only pass hexadecimal
// object IDs to the line-based batch protocol, never a user-controlled path.
fn tracked(root: &Path, revision: Option<&str>) -> Result<Files> {
    let args = match revision {
        Some(id) => vec!["ls-tree", "-rz", id, "--", "."],
        None => vec!["ls-files", "--stage", "-z", "--", "."],
    };
    let bytes = git(root, &args, 32 << 20)?;
    let mut files = Files::new();
    for record in std::str::from_utf8(&bytes)?.split_terminator('\0') {
        let (header, path) = record.split_once('\t').context("Invalid Git record")?;
        let fields: Vec<_> = header.split_whitespace().collect();
        ensure!(fields.len() == 3, "Invalid Git file metadata");
        if !fields[0].starts_with("100") || !eligible(path) {
            continue;
        }
        ensure!(
            revision.is_some() || fields[2] == "0",
            "Resolve staged conflicts before comparing architecture."
        );
        let hash = fields[if revision.is_some() { 2 } else { 1 }];
        ensure!(
            hash.bytes().all(|c| c.is_ascii_hexdigit()),
            "Invalid object ID"
        );
        files.insert(path.into(), hash.into());
    }
    Ok(files)
}

fn each_blob(root: &Path, files: Files, mut inspect: impl FnMut(String, &str)) -> Result<()> {
    ensure!(
        files.len() <= MAX_FILES,
        "Open a smaller project. Limit is {MAX_FILES} source files per revision."
    );
    let mut child = command(root, &["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let result = (|| -> Result<()> {
        let mut total = 0;
        for (path, oid) in files {
            let text = if oid.is_empty() {
                source(root, None, &path)?
            } else {
                writeln!(input, "{oid}")?;
                let mut header = String::new();
                output.read_line(&mut header)?;
                let size: usize = header
                    .split_whitespace()
                    .nth(2)
                    .context("Missing Git blob")?
                    .parse()?;
                ensure!(size <= LIMIT, "{path} exceeds the 2 MiB source limit");
                let mut data = vec![0; size + 1];
                output.read_exact(&mut data)?;
                ensure!(data.pop() == Some(b'\n'), "Incomplete Git record");
                String::from_utf8(data).with_context(|| format!("{path} is not UTF-8"))?
            };
            total += text.len();
            ensure!(
                total <= MAX_BYTES,
                "Open a smaller project. Limit is 128 MiB per revision."
            );
            ensure!(!text.contains('\0'), "Binary source at {path}");
            inspect(path, &text);
        }
        Ok(())
    })();
    drop(input);
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    ensure!(status.success(), "Git stopped while reading blobs.");
    Ok(())
}

fn read_tree(root: &Path, files: Files) -> Result<Snapshot> {
    let mut idx = Index::new(".");
    each_blob(root, files, |path, text| {
        let rel = Path::new(&path);
        let lang = walk::lang_of(rel);
        let (symbols, calls, imports) = pipeline::extract_symbols(&path, &lang, text);
        idx.symbols.extend(symbols);
        idx.call_sites.extend(calls);
        idx.imports.extend(imports);
        idx.files.push(FileEntry {
            lang,
            is_entrypoint: walk::is_entrypoint(rel, text),
            path,
            mtime: 0,
            lines: text.lines().count(),
        });
    })?;
    Ok(snapshot(idx))
}

fn snapshot(idx: Index) -> Snapshot {
    let mut s = Snapshot {
        paths: idx.files.iter().map(|f| f.path.clone()).collect(),
        ..Default::default()
    };
    let mut nodes = BTreeMap::new();
    let mut graph = petgraph::graph::DiGraph::<&str, ()>::new();
    for f in &idx.files {
        if f.is_entrypoint || walk::test_path(&f.path) {
            s.starts.insert(f.path.clone());
        }
        nodes.insert(f.path.as_str(), graph.add_node(&f.path));
    }
    let mut symbols = BTreeMap::new();
    for sym in &idx.symbols {
        let name = match &sym.container {
            Some(c) => format!("{c}::{}", sym.name),
            None => sym.name.clone(),
        };
        let key = (sym.file.clone(), name);
        if matches!(sym.kind, SymbolKind::Function | SymbolKind::Method) {
            s.definitions
                .entry(key.clone())
                .and_modify(|v| *v = None)
                .or_insert(Some((sym.start_line, 0)));
        }
        symbols
            .entry(&sym.id)
            .and_modify(|v| *v = None)
            .or_insert(Some(key));
    }
    let mut add = |from: &str, to: &str, line, confidence| {
        if from == to {
            return;
        }
        let ev = s.links.entry((from.to_owned(), to.to_owned())).or_default();
        if confidence == Confidence::Exact {
            ev.exact += 1;
        } else {
            ev.inferred += 1;
        }
        if line > 0 {
            ev.first_call.get_or_insert(line);
        }
    };
    for (site, e) in
        idx.call_sites
            .iter()
            .zip(resolve::resolve(&idx.files, &idx.symbols, &idx.call_sites))
    {
        if !matches!(e.confidence, Confidence::Exact | Confidence::NameOnly) {
            s.gaps += 1;
            continue;
        }
        let Some(Some(key)) = symbols.get(&e.callee) else {
            s.gaps += 1;
            continue;
        };
        if let Some(Some((_, count))) = s.definitions.get_mut(key) {
            if *count == 0 {
                s.first_caller
                    .insert(key.clone(), (site.file.clone(), site.line, e.confidence));
            }
            *count += 1;
        }
        add(&site.file, &key.0, site.line, e.confidence);
    }
    for e in resolve::resolve_imports(&idx.files, &idx.imports) {
        if matches!(e.confidence, Confidence::Exact | Confidence::NameOnly) {
            add(&e.caller, &e.callee, 0, e.confidence);
        } else {
            s.gaps += 1;
        }
    }
    for (a, b) in s.links.keys() {
        graph.add_edge(nodes[a.as_str()], nodes[b.as_str()], ());
    }
    for group in petgraph::algo::kosaraju_scc(&graph)
        .into_iter()
        .filter(|g| g.len() > 1)
    {
        let mut paths: Vec<_> = group.iter().map(|&n| graph[n].to_string()).collect();
        paths.sort();
        s.cycles.insert(paths);
    }
    s
}

impl Comparison {
    pub fn architecture(&self, root: &Path) -> Result<Report> {
        let base = tracked(root, Some(&self.base))?;
        let changed: BTreeSet<_> = self
            .changes
            .iter()
            .flat_map(|c| std::iter::once(c.path.clone()).chain(c.previous.clone()))
            .collect();
        let target = match &self.target {
            Target::Revision(id) => tracked(root, Some(id))?,
            Target::Staged => tracked(root, None)?,
            Target::Worktree => {
                let mut files = base.clone();
                for change in &self.changes {
                    if let Some(old) = &change.previous {
                        files.remove(old);
                    }
                    if change.status == 'D' {
                        files.remove(&change.path);
                    } else if eligible(&change.path) {
                        files.insert(change.path.clone(), String::new());
                    }
                }
                files
            }
        };
        let mut a = read_tree(root, base)?;
        let mut b = read_tree(root, target)?;
        let mut report = Report {
            files: [a.paths.len(), b.paths.len()],
            gaps: [a.gaps, b.gaps],
            cycles: b.cycles.difference(&a.cycles).cloned().collect(),
            ..Default::default()
        };
        for path in a.paths.union(&b.paths) {
            let status = if !a.paths.contains(path) {
                '+'
            } else if !b.paths.contains(path) {
                '-'
            } else if changed.contains(path) {
                '~'
            } else {
                ' '
            };
            report.nodes.insert(
                path.clone(),
                FileNode {
                    status,
                    incoming: vec![],
                    outgoing: vec![],
                },
            );
        }
        for (key, entry) in &b.definitions {
            if let Some((line, 0)) = entry {
                if matches!(a.definitions.get(key), Some(Some((_, 1..)))) {
                    report
                        .former
                        .push(a.first_caller.remove(key).context("Missing old caller")?);
                    report.lost.push((key.0.clone(), key.1.clone(), *line));
                }
            }
        }

        for pair in a
            .links
            .keys()
            .chain(b.links.keys())
            .cloned()
            .collect::<BTreeSet<_>>()
        {
            let before = a.links.remove(&pair);
            let after = b.links.remove(&pair);
            let (from, to) = pair;
            let status = match (&before, &after) {
                (None, _) => '+',
                (_, None) => '-',
                (Some(x), Some(y)) if (x.exact, x.inferred) != (y.exact, y.inferred) => '~',
                _ if changed.contains(&from) || changed.contains(&to) => '?',
                _ => ' ',
            };
            for (name, incoming) in [(&from, false), (&to, true)] {
                let node = report
                    .nodes
                    .get_mut(name)
                    .context("Missing dependency endpoint")?;
                if status != ' ' && node.status == ' ' {
                    node.status = '?';
                }
                let list = if incoming {
                    &mut node.incoming
                } else {
                    &mut node.outgoing
                };
                list.push(report.links.len());
            }
            report.links.push(Relation {
                from,
                to,
                before,
                after,
                status,
            });
        }
        let mut seen = changed.clone();
        let mut queue: VecDeque<_> = changed.into_iter().map(|p| (p.clone(), p, 0)).collect();
        while let Some((path, origin, depth)) = queue.pop_front() {
            if b.starts.contains(&path) {
                report.affected.push((path.clone(), origin.clone(), depth));
            }
            if let Some(node) = report.nodes.get(&path) {
                for &edge in &node.incoming {
                    let rel = &report.links[edge];
                    let parent = &rel.from;
                    if rel.after.is_some() && seen.insert(parent.clone()) {
                        report.via.insert(parent.clone(), edge);
                        queue.push_back((parent.clone(), origin.clone(), depth + 1));
                    }
                }
            }
        }
        Ok(report)
    }
}

impl Report {
    /// The BFS forest stores only one edge per dependent, even for shared chains.
    pub fn witness(&self, start: &str) -> Vec<usize> {
        let mut path = Vec::new();
        let mut current = start;
        while let Some(&i) = self.via.get(current) {
            path.push(i);
            current = &self.links[i].to;
        }
        path
    }

    /// Edges internal to the actual strongly connected component. The
    /// alphabetical file list alone does not imply an order of calls.
    pub fn cycle_links(&self, group: usize) -> Vec<usize> {
        let paths = &self.cycles[group];
        paths
            .iter()
            .flat_map(|p| self.nodes[p].outgoing.iter().copied())
            .filter(|&i| {
                let e = &self.links[i];
                e.after.is_some() && paths.binary_search(&e.to).is_ok()
            })
            .collect()
    }
}

impl Comparison {
    /// Read a bounded source excerpt for a path in the selected comparison.
    pub fn excerpt(
        &self,
        root: &Path,
        before: bool,
        file: &str,
        line: Option<usize>,
    ) -> Result<Vec<(usize, String)>> {
        ensure!(
            !file.is_empty()
                && Path::new(file)
                    .components()
                    .all(|p| matches!(p, std::path::Component::Normal(_))),
            "Use a repository-relative file"
        );
        let rev = if before {
            Some(self.base.as_str())
        } else {
            match &self.target {
                Target::Revision(r) => Some(r.as_str()),
                Target::Staged => Some(""),
                Target::Worktree => None,
            }
        };
        let text = source(root, rev, file)?;
        let start = line.unwrap_or(1).saturating_sub(4);
        Ok(text
            .lines()
            .enumerate()
            .skip(start)
            .take(if line.is_some() { 8 } else { 50 })
            .map(|(n, s)| (n + 1, s.chars().take(1024).collect()))
            .collect())
    }
}

mod projects;
pub use projects::{boundaries, timeline, Boundaries, Point};

#[cfg(test)]
mod evidence_tests {
    use super::*;

    #[test]
    fn mixed_links_keep_both_counts() {
        let evidence = Evidence {
            exact: 2,
            inferred: 3,
            first_call: Some(9),
        };
        assert_eq!(evidence.summary(), "2 exact, 3 inferred");
    }
}
