//! Read-only local Git comparisons. Never switch branches or write a tree.
//! Resolve revisions before comparing. Only inspect source for the selected file.
use anyhow::{bail, ensure, Context, Result};
use std::{
    collections::BTreeMap,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Target {
    #[default]
    Worktree,
    Staged,
    Revision(String),
}

#[derive(Clone, Debug)]
pub struct Change {
    pub status: char,
    pub path: String,
    pub previous: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub base: String,
    pub target: Target,
    pub head: Option<String>,
    pub changes: Vec<Change>,
}

fn git(root: &Path, args: &[&str], limit: usize) -> Result<Vec<u8>> {
    let mut cmd = Command::new("git");
    cmd.current_dir(root)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "--no-optional-locks",
            "--no-pager",
            "--literal-pathspecs",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "submodule.recurse=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
    ] {
        cmd.env_remove(key);
    }
    let mut child = cmd
        .spawn()
        .context("Git could not start. Check that Git is installed.")?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes);
    if bytes.len() > limit || read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    read?;
    ensure!(bytes.len() <= limit, "Git output exceeds the preview limit");
    ensure!(
        status.success(),
        "Git could not read this comparison. Check the revision and repository."
    );
    Ok(bytes)
}

fn revision(root: &Path, name: &str) -> Result<String> {
    ensure!(!name.trim().is_empty(), "Enter a commit or branch.");
    let value = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{}^{{commit}}", name.trim()),
        ],
        256,
    )
    .with_context(|| format!("Cannot resolve {name} to a local commit"))?;
    Ok(String::from_utf8(value)?.trim().into())
}
fn arguments<'a>(base: &'a str, target: &'a Target) -> Vec<&'a str> {
    let mut args = vec![
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--relative",
        "--find-renames",
        "--ignore-submodules=all",
    ];
    if *target == Target::Staged {
        args.push("--cached");
    }
    args.push(base);
    if let Target::Revision(rev) = target {
        args.push(rev);
    }
    args
}

pub fn compare(root: &Path, base: &str, target: Target) -> Result<Comparison> {
    ensure!(
        git(root, &["rev-parse", "--is-inside-work-tree"], 32)
            .ok()
            .as_deref()
            == Some(b"true\n"),
        "Open a local Git working tree with Git installed."
    );
    let head = revision(root, "HEAD").ok();
    let base = if base.trim() == "HEAD" && head.is_none() {
        // hash-object without -w computes the empty tree name without storing it.
        String::from_utf8(git(root, &["hash-object", "-t", "tree", "--stdin"], 256)?)?
            .trim()
            .into()
    } else {
        revision(root, base)?
    };
    let target = match target {
        Target::Revision(t) => Target::Revision(revision(root, &t)?),
        other => other,
    };
    let mut args = arguments(&base, &target);
    args.extend(["--name-status", "-z", "--", "."]);
    let output = git(root, &args, 32 << 20)?;
    let mut records = std::str::from_utf8(&output)
        .context("A changed path is not UTF-8")?
        .split_terminator('\0');
    let mut changes = vec![];
    while let Some(code) = records.next() {
        let status = code.chars().next().context("Empty status")?;
        let mut next = || records.next().context("Missing path");
        let previous = if matches!(status, 'R' | 'C') {
            Some(next()?.into())
        } else {
            None
        };
        changes.push(Change {
            status,
            previous,
            path: next()?.into(),
        });
    }
    if target == Target::Worktree {
        let extra = git(
            root,
            &[
                "ls-files",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                ".",
            ],
            32 << 20,
        )?;
        for path in std::str::from_utf8(&extra)?.split_terminator('\0') {
            if !path.split('/').any(|p| p == ".repowalk") {
                changes.push(Change {
                    status: '?',
                    path: path.into(),
                    previous: None,
                });
            }
        }
    }
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Comparison {
        base,
        target,
        head,
        changes,
    })
}

const LIMIT: usize = 2 << 20;
fn source(root: &Path, rev: Option<&str>, path: &str) -> Result<String> {
    let bytes = if let Some(rev) = rev {
        git(
            root,
            &["cat-file", "blob", &format!("{rev}:./{path}")],
            LIMIT,
        )?
    } else {
        let full = root.join(path);
        let meta = full.symlink_metadata()?;
        ensure!(
            meta.is_file() && full.canonicalize()?.starts_with(root.canonicalize()?),
            "Skipping symlink or non-file"
        );
        let mut b = vec![];
        std::fs::File::open(&full)?
            .take(LIMIT as u64 + 1)
            .read_to_end(&mut b)?;
        ensure!(b.len() <= LIMIT, "File exceeds the 2 MiB preview limit");
        b
    };
    if bytes.contains(&0) {
        bail!("Binary file. No text preview.")
    }
    String::from_utf8(bytes).context("File is not UTF-8")
}

#[derive(Default, Debug)]
pub struct Detail {
    pub symbols: Vec<(char, String)>,
    pub dependencies: Vec<(char, String)>,
    pub patch: Vec<String>,
}

type Facts = BTreeMap<String, Vec<String>>;
fn facts(path: &str, src: &str) -> (Facts, Facts) {
    let lang = crate::walk::lang_of(Path::new(path));
    let (symbols, _, imports) = crate::pipeline::extract_symbols(path, &lang, src);
    let mut definitions = Facts::new();
    let lines: Vec<_> = src.lines().collect();
    for s in symbols {
        let name = match s.container {
            Some(c) => format!("{c}::{}", s.name),
            None => s.name,
        };
        let body = lines
            .get(s.start_line.saturating_sub(1)..s.end_line.min(lines.len()))
            .unwrap_or(&[])
            .join("\n");
        definitions.entry(name).or_default().push(body);
    }
    let imports = imports.into_iter().map(|i| (i.target, vec![])).collect();
    (definitions, imports)
}

fn delta(old: Facts, new: Facts) -> Vec<(char, String)> {
    let mut changes = Vec::new();
    for (name, body) in &old {
        match new.get(name) {
            None => changes.push(('-', name.clone())),
            Some(now) if now != body => changes.push(('~', name.clone())),
            _ => (),
        }
    }
    changes.extend(
        new.into_keys()
            .filter(|k| !old.contains_key(k))
            .map(|k| ('+', k)),
    );
    changes
}

impl Comparison {
    pub fn detail(&self, root: &Path, i: usize) -> Result<Detail> {
        let change = self.changes.get(i).context("Select a changed file")?;
        let old_path = change.previous.as_deref().unwrap_or(&change.path);
        let before = if matches!(change.status, 'A' | '?') {
            String::new()
        } else {
            source(root, Some(&self.base), old_path)?
        };
        let after = if change.status == 'D' {
            String::new()
        } else {
            source(
                root,
                match &self.target {
                    Target::Staged => Some(""),
                    Target::Worktree => None,
                    Target::Revision(r) => Some(r.as_str()),
                },
                &change.path,
            )?
        };
        let (os, oi) = facts(old_path, &before);
        let (ns, ni) = facts(&change.path, &after);
        let patch = if change.status == '?' {
            after.lines().map(|l| format!("+{l}")).collect()
        } else {
            let mut args = arguments(&self.base, &self.target);
            args.extend(["--unified=3", "--", old_path]);
            if old_path != change.path {
                args.push(&change.path);
            }
            String::from_utf8(git(root, &args, 4 << 20)?)?
                .lines()
                .map(str::to_owned)
                .collect()
        };
        Ok(Detail {
            symbols: delta(os, ns),
            dependencies: delta(oi, ni),
            patch,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn local_review_handles_unborn_staging_renames_and_history_without_mutation() {
        let root = std::env::temp_dir().join(format!("repowalk-review-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        assert!(compare(&root, "HEAD", Target::Worktree).is_err());
        let run = |args: &[&str]| {
            let status = Command::new("git")
                .current_dir(&root)
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=dev@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "{args:?}");
        };
        run(&["init", "-q", "-b", "main"]);
        fs::create_dir(root.join("part")).unwrap();
        let path = "part/-a b.py";
        fs::write(root.join(path), "import sys\ndef run(): return 1\n").unwrap();
        run(&["add", "."]);
        let sub = root.join("part");
        let initial = compare(&sub, "HEAD", Target::Staged).unwrap();
        assert!(initial.head.is_none());
        assert_eq!(initial.changes[0].path, "-a b.py");
        assert_eq!(
            initial.detail(&sub, 0).unwrap().symbols,
            vec![('+', "run".to_string())]
        );
        run(&["commit", "-qm", "one"]);
        let first = revision(&root, "HEAD").unwrap();
        run(&["mv", path, "part/x.py"]);
        let staged = compare(&root, "HEAD", Target::Staged).unwrap();
        assert_eq!(staged.changes[0].previous.as_deref(), Some(path));
        run(&["commit", "-qm", "two"]);
        run(&["checkout", "-q", "--detach"]);
        fs::write(root.join("part/x.py"), "import os\ndef run(): return 2\n").unwrap();
        fs::write(root.join("part/a.bin"), [1, 0, 2]).unwrap();
        let index = fs::read(root.join(".git/index")).unwrap();
        let diff = compare(&sub, "HEAD", Target::Worktree).unwrap();
        assert_eq!(diff.changes.len(), 2);
        assert!(diff
            .detail(&sub, 0)
            .unwrap_err()
            .to_string()
            .contains("Binary"));
        let detail = diff.detail(&sub, 1).unwrap();
        assert_eq!(detail.symbols, vec![('~', "run".into())]);
        assert_eq!(
            detail.dependencies,
            vec![('-', "sys".into()), ('+', "os".into())]
        );
        let history = compare(&root, &first, Target::Revision("main".into())).unwrap();
        assert_eq!(history.changes.len(), 1);
        assert_eq!(history.changes[0].status, 'R');
        assert!(compare(&sub, "--help", Target::Worktree).is_err());
        fs::remove_file(root.join("part/x.py")).unwrap();
        let deleted = compare(&sub, "HEAD", Target::Worktree).unwrap();
        assert_eq!(deleted.changes[1].status, 'D');
        assert_eq!(deleted.detail(&sub, 1).unwrap().symbols[0].0, '-');
        assert_eq!(index, fs::read(root.join(".git/index")).unwrap());
        fs::remove_dir_all(root).unwrap();
    }
}
