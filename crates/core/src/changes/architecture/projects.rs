//! Explicit, read-only snapshots. Project identity is the canonical local root,
//! never a basename or remote URL. No checkout, fetch or third-party code.
use super::{each_blob, read_tree, tracked, walk};
use crate::{
    changes::{self, Commit},
    discover,
};
use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

pub struct Point {
    pub commit: Commit,
    pub files: usize,
    pub definitions: usize,
    pub links: usize,
    pub cycles: usize,
    pub gaps: usize,
}

/// Compare consecutive displayed snapshots, which may straddle a merge.
pub fn timeline(root: &Path, cancelled: impl Fn() -> bool) -> Result<Vec<Point>> {
    let mut rows = vec![];
    for commit in changes::history(root)?.into_iter().take(8) {
        ensure!(!cancelled(), "Timeline cancelled");
        let snap = read_tree(root, tracked(root, Some(&commit.id))?)?;
        rows.push(Point {
            commit,
            files: snap.paths.len(),
            definitions: snap.definitions.len(),
            links: snap.links.len(),
            cycles: snap.cycles.len(),
            gaps: snap.gaps,
        });
    }
    Ok(rows)
}

#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub head: String,
    pub endpoints: usize,
    pub limited: bool,
}
#[derive(Debug)]
pub struct Site {
    pub project: usize,
    pub file: String,
    pub line: usize,
    pub api: String,
    pub path: String,
    pub handlers: Vec<String>,
}

#[derive(Default, Debug)]
pub struct Boundaries {
    pub projects: Vec<Project>,
    pub sites: Vec<Site>,
    pub pairs: Vec<(usize, usize)>,
    pub limited: bool,
}

impl Boundaries {
    pub fn excerpt(&self, id: usize) -> Result<Vec<(usize, String)>> {
        let site = self.sites.get(id).context("Missing endpoint")?;
        let project = &self.projects[site.project];
        changes::Comparison {
            base: project.head.clone(),
            target: changes::Target::Worktree,
            head: None,
            changes: vec![],
        }
        .excerpt(&project.root, true, &site.file, Some(site.line))
    }
}

pub fn boundaries(roots: &[PathBuf], cancelled: impl Fn() -> bool) -> Result<Boundaries> {
    ensure!(
        (2..=6).contains(&roots.len()),
        "Choose two to six local Git checkouts."
    );
    let mut out = Boundaries::default();
    let mut seen = BTreeSet::new();
    let mut routes = BTreeMap::<String, BTreeMap<usize, Vec<usize>>>::new();
    let mut requests = vec![];
    for root in roots {
        ensure!(!cancelled(), "Scan cancelled");
        let root = root
            .canonicalize()
            .with_context(|| format!("Cannot open {}", root.display()))?;
        ensure!(seen.insert(root.clone()), "A checkout was selected twice.");
        let head = changes::local_head(&root)
            .with_context(|| format!("Missing local commit in {}", root.display()))?;
        let files = tracked(&root, Some(&head))?;
        let project = out.projects.len();
        let start = out.sites.len();
        let mut count = 0;
        each_blob(&root, files, |path, text| {
            if count >= discover::CAP || cancelled() {
                return;
            }
            let mut signals = vec![];
            discover::collect(
                0,
                &path,
                &walk::lang_of(Path::new(&path)),
                text,
                &mut signals,
            );
            for site in signals.into_iter().take(discover::CAP - count) {
                count += 1;
                if !matches!(site.kind, "Request" | "Route") {
                    continue;
                }
                let Some((api, url)) = site.name.split_once("  ") else {
                    continue;
                };
                let i = out.sites.len();
                if site.kind == "Route" {
                    routes
                        .entry(url.into())
                        .or_default()
                        .entry(project)
                        .or_default()
                        .push(i);
                } else {
                    requests.push(i);
                }
                out.sites.push(Site {
                    project,
                    file: path.clone(),
                    line: site.line,
                    api: api.into(),
                    path: url.into(),
                    handlers: site.callbacks,
                });
            }
        })?;
        out.projects.push(Project {
            root,
            head,
            endpoints: out.sites.len() - start,
            limited: count >= discover::CAP,
        });
    }
    ensure!(!cancelled(), "Scan cancelled");
    for i in requests {
        if let Some(matches) = routes.get(&out.sites[i].path) {
            for &j in matches
                .iter()
                .filter(|(id, _)| **id != out.sites[i].project)
                .flat_map(|(_, v)| v)
            {
                if out.pairs.len() == 10_000 {
                    out.limited = true;
                    return Ok(out);
                }
                out.pairs.push((i, j));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, process::Command};
    #[test]
    fn matching_commit_sources_and_history_are_stable_after_disk_edits() {
        let root = std::env::temp_dir().join(format!("rw-projects-{}", std::process::id()));
        let roots = [root.join("ui/shop"), root.join("api/shop")];
        for (i, path) in roots.iter().enumerate() {
            fs::create_dir_all(path).unwrap();
            let run = |args: &[&str]| {
                assert!(Command::new("git")
                    .current_dir(path)
                    .args([
                        "-c",
                        "user.name=Test",
                        "-c",
                        "user.email=test@example.invalid",
                        "-c",
                        "commit.gpgsign=false",
                        "-c",
                        "core.hooksPath=/dev/null"
                    ])
                    .args(args)
                    .status()
                    .unwrap()
                    .success())
            };
            run(&["init", "-q"]);
            fs::write(
                path.join("index.ts"),
                if i == 0 {
                    "fetch('/pay');"
                } else {
                    "router.post('/pay',save);router.post('/pay',verify);"
                },
            )
            .unwrap();
            run(&["add", "."]);
            run(&["commit", "-qm", "routes"]);
            fs::write(path.join("lib.ts"), "export function save() {}").unwrap();
            run(&["add", "."]);
            run(&["commit", "-qm", "helper"]);
            fs::write(path.join("index.ts"), "fetch('/other')").unwrap();
        }
        let links = boundaries(&roots, || false).unwrap();
        assert_eq!(links.pairs.len(), 2);
        assert_eq!(links.projects[0].endpoints, 1);
        assert!(links.excerpt(0).unwrap()[0].1.contains("/pay"));
        assert!(boundaries(&[roots[0].clone(), roots[0].clone()], || false).is_err());
        assert!(timeline(&roots[0], || true).is_err());
        let points = timeline(&roots[0], || false).unwrap();
        assert_eq!((points[0].files, points[1].files), (2, 1));
        fs::remove_dir_all(root).unwrap();
    }
}
