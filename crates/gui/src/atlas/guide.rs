//! Evidence for the project landing page. Computed by the indexing worker.
use super::{Catalog, Index, Kind};
use repowalk_core::{
    analysis::Analysis,
    analyze::Lang,
    walk::{is_auxiliary_path, test_path},
};
use std::{collections::BTreeMap, io::Read, path::Path};

#[derive(Default)]
pub struct Guide {
    pub details: super::details::Details,
    pub source_files: usize,
    pub packages: Vec<(usize, usize)>,
    pub description: Option<(String, usize, String)>,
    pub decisions: Vec<(usize, u32)>,
}

pub struct Boundary {
    pub from: usize,
    pub to: usize,
    pub links: usize,
    pub exact: usize,
    pub edge: usize,
}

pub fn groups(c: &mut Catalog, idx: &Index) -> Vec<usize> {
    let mut manifests = BTreeMap::new();
    for f in &idx.files {
        if Lang::from_walk(&f.lang).is_some() {
            c.guide.source_files += 1;
        }
        let id = c.ids[&f.path];
        let file = &c.nodes[id];
        if matches!(
            file.label.as_str(),
            "Cargo.toml" | "package.json" | "go.mod" | "pyproject.toml" | "setup.cfg" | "deno.json"
        ) {
            manifests.entry(file.parent).or_insert(id);
        }
    }
    c.guide.packages = manifests
        .iter()
        .map(|(&folder, &file)| (folder, file))
        .collect();
    c.guide.packages.sort_by_key(|&(id, _)| {
        (
            is_auxiliary_path(&c.nodes[id].key),
            std::cmp::Reverse(c.nodes[id].lines),
            &c.nodes[id].key,
        )
    });
    // Parents precede children. Nested package manifests override the
    // directory heuristic. The repository root still groups by top folder.
    let mut groups = vec![0; c.nodes.len()];
    for (id, n) in c.nodes.iter().enumerate().skip(1) {
        groups[id] = if n.parent == 0 || manifests.contains_key(&id) {
            id
        } else {
            groups[n.parent]
        };
    }
    groups
}

fn description(idx: &Index) -> Option<(String, usize, String)> {
    let path = &idx
        .files
        .iter()
        .find(|f| {
            matches!(
                f.path.to_ascii_lowercase().as_str(),
                "readme.md" | "readme.rst" | "readme.txt" | "readme"
            )
        })?
        .path;
    let full = Path::new(&idx.repo_root).join(path);
    if !full.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = vec![];
    std::fs::File::open(full)
        .ok()?
        .take(8192)
        .read_to_end(&mut bytes)
        .ok()?;
    let mut fence = false;
    for (i, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
        let s = line.trim();
        if s.starts_with("```") || s.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence
            || s.len() < 30
            || s.starts_with(['#', '[', '!', '<', '|', '-', '>'])
            || s.contains("](")
            || s.contains("://")
        {
            continue;
        }
        if s.split_whitespace().count() >= 5 {
            return Some((path.clone(), i + 1, s.chars().take(220).collect()));
        }
    }
    None
}

impl Catalog {
    pub fn prepare_guide(&mut self, idx: &Index, analysis: &Analysis) {
        self.guide.details = super::details::Details::build(self, idx, analysis);
        self.guide.description = description(idx);
        let mut candidates = Vec::new();
        for cfg in &analysis.cfgs {
            let Some(&id) = self.ids.get(&cfg.symbol) else {
                continue;
            };
            let Kind::Symbol(i) = self.nodes[id].kind else {
                continue;
            };
            let f = &idx.symbols[i].file;
            if cfg.cyclomatic < 2 || is_auxiliary_path(f) || test_path(f) {
                continue;
            }
            candidates.push((id, cfg.cyclomatic));
        }
        candidates.sort_unstable_by_key(|&(id, cc)| (std::cmp::Reverse(cc), &self.nodes[id].key));
        self.guide.decisions = candidates.into_iter().take(5).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::model::{Confidence, Edge, EdgeKind, FileEntry};
    #[test]
    fn nested_packages_with_identical_leaf_names_remain_distinct() {
        let mut idx = Index::new("example");
        for path in [
            "package.json",
            "apps/a/package.json",
            "apps/a/src/lib.ts",
            "apps/b/package.json",
            "apps/b/src/lib.ts",
        ] {
            idx.files.push(FileEntry {
                path: path.into(),
                lang: if path.ends_with(".ts") {
                    "typescript"
                } else {
                    "json"
                }
                .into(),
                mtime: 0,
                lines: 5,
                is_entrypoint: false,
            });
        }
        for confidence in [
            Confidence::Exact,
            Confidence::NameOnly,
            Confidence::Ambiguous,
        ] {
            idx.edges.push(Edge {
                caller: "apps/a/src/lib.ts".into(),
                callee: "apps/b/src/lib.ts".into(),
                kind: EdgeKind::Import,
                confidence,
                line: 0,
            });
        }
        let c = Catalog::build(&idx);
        assert_eq!(c.guide.source_files, 2);
        assert_eq!(c.guide.packages.len(), 3);
        assert_eq!(c.boundaries.len(), 1);
        let focus = c.ids["apps/a/src/lib.ts"];
        let grouped = c.view(
            &idx,
            focus,
            super::super::Filter {
                grouped: true,
                ..Default::default()
            },
        );
        assert_eq!(grouped.outgoing, vec![(c.ids["apps/b"], 2)]);
        assert_eq!((grouped.incomplete, grouped.exact), (1, 1));
        assert_eq!(grouped.evidence.len(), 3);
        assert_eq!(
            c.view(&idx, focus, Default::default()).outgoing,
            vec![(c.ids["apps/b/src/lib.ts"], 2)]
        );
        let b = &c.boundaries[0];
        assert_eq!(
            (b.from, b.to, b.links, b.exact),
            (c.ids["apps/a"], c.ids["apps/b"], 2, 1)
        );
    }
}
