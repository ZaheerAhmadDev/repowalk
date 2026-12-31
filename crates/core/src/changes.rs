//! Read-only local Git comparisons. Never switch branches or write a tree.
//! Resolve revisions before comparing. Broader snapshot inspection requires an explicit request.
pub mod activity;
pub mod architecture;
pub mod checklist;
pub mod hits;
mod packages;
pub mod pull_request;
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

fn command(root: &Path, args: &[&str]) -> Command {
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
    cmd
}

fn git(root: &Path, args: &[&str], limit: usize) -> Result<Vec<u8>> {
    let mut child = command(root, args)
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

/// Extract just a GitHub slug from a local origin for Markdown permalinks.
/// Do not return credentials, arbitrary hosts, query strings or branch names.
pub fn github_slug(root: &Path) -> Option<String> {
    let raw = String::from_utf8(
        git(
            root,
            &["config", "--local", "--get", "remote.origin.url"],
            2048,
        )
        .ok()?,
    )
    .ok()?;
    let remote = raw.trim();
    let path = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .iter()
    .find_map(|prefix| remote.strip_prefix(prefix))?
    .trim_end_matches('/');
    let slug = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = slug.split_once('/')?;
    let safe = |s: &str| {
        !matches!(s, "" | "." | "..")
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    (safe(owner) && safe(name)).then(|| slug.to_owned())
}

/// Construct a URL only for a GitHub repository and an immutable commit.
pub fn github_blob(slug: &str, sha: &str, prefix: &str, path: &str) -> Option<String> {
    let (owner, repo) = slug.split_once('/')?;
    for part in [owner, repo] {
        if matches!(part, "" | "." | "..")
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return None;
        }
    }

    if !matches!(sha.len(), 40 | 64) || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let name = format!("{prefix}{path}");
    if name.split('/').any(|p| matches!(p, "" | "." | "..")) {
        return None;
    }
    let mut url = format!("https://github.com/{slug}/blob/{sha}/");
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            url.push(char::from(b));
        } else {
            use std::fmt::Write;
            write!(url, "%{b:02X}").ok()?;
        }
    }
    Some(url)
}

/// Local comparison only. No network requests or clipboard changes on failure.
pub fn selection_link(
    root: &Path,
    sha: &str,
    path: &str,
    line: usize,
    buffer: Option<&str>,
) -> Result<String> {
    ensure!(
        !path.contains('\\')
            && !Path::new(path).is_absolute()
            && path.split('/').all(|s| !matches!(s, "" | "." | "..")),
        "Expected a project-relative file"
    );
    let slug =
        github_slug(root).context("The local origin is not a recognized GitHub repository.")?;
    let prefix = project_prefix(root).context("Cannot locate project inside the Git checkout.")?;
    let url = github_blob(&slug, sha, &prefix, path).context("Invalid Git revision or path.")?;
    let saved = source(root, None, path)?;
    ensure!(
        buffer.is_none_or(|s| s == saved) && matches_revision(root, sha, path, &saved),
        "Source differs from the indexed commit. Copy the local location instead."
    );
    ensure!(
        line > 0 && saved.lines().nth(line - 1).is_some(),
        "Selected line is outside the committed source."
    );
    Ok(format!("{url}#L{line}"))
}

/// Project directory relative to the local Git root. Preserve spaces in names.
pub fn project_prefix(root: &Path) -> Option<String> {
    let raw = git(root, &["rev-parse", "--show-prefix"], 8192).ok()?;
    let prefix = std::str::from_utf8(&raw).ok()?.strip_suffix('\n')?;
    let prefix = prefix.strip_suffix('\r').unwrap_or(prefix);
    (prefix.is_empty() || prefix.ends_with('/')).then(|| prefix.to_owned())
}

/// Optional evidence label only. A working tree can differ from this commit.
pub fn local_head(root: &Path) -> Option<String> {
    revision(root, "HEAD")
        .ok()
        .filter(|s| s.len() >= 10 && s.bytes().all(|c| c.is_ascii_hexdigit()))
}

pub(crate) fn revision(root: &Path, name: &str) -> Result<String> {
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

#[derive(Debug)]
pub struct Commit {
    pub id: String,
    pub date: String,
    pub subject: String,
}

/// Ask Git which commits changed this line in the exact saved reader version.
pub fn line_history(root: &Path, file: &str, line: usize, stamp: u64) -> Result<Vec<Commit>> {
    ensure!(
        !file.is_empty()
            && !file.chars().any(char::is_control)
            && Path::new(file)
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_))),
        "Select a project file"
    );
    let head = revision(root, "HEAD")?;
    let text = source(root, Some(&head), file).context("File unavailable at HEAD")?;
    ensure!(
        crate::reader::version(&text) == stamp,
        "The selected buffer differs from HEAD. Review local changes first."
    );
    ensure!(
        (1..=text.lines().count()).contains(&line),
        "Select a non-virtual source line"
    );
    let range = format!("{line},{line}:./{file}");
    let output = git(
        root,
        &[
            "log",
            "--no-show-signature",
            "--no-decorate",
            "--no-ext-diff",
            "--no-textconv",
            "--no-patch",
            "-100",
            "--date=format-local:%Y-%m-%d",
            "--format=%H%x00%cd%x00%s",
            "-L",
            &range,
            &head,
        ],
        1 << 20,
    )?;
    String::from_utf8_lossy(&output)
        .lines()
        .filter(|row| !row.is_empty())
        .map(|row| {
            let mut parts = row.splitn(3, '\0');
            let id = parts.next().context("Missing commit identifier")?;
            ensure!(
                id.len() == head.len() && id.bytes().all(|c| c.is_ascii_hexdigit()),
                "Bad history record"
            );
            Ok(Commit {
                id: id.into(),
                date: parts.next().context("Missing date")?.into(),
                subject: parts
                    .next()
                    .context("Missing subject")?
                    .escape_debug()
                    .to_string(),
            })
        })
        .collect()
}

/// Latest commits touching the open project. Never populate this by fetching.
pub fn history(root: &Path) -> Result<Vec<Commit>> {
    recent_history(root, false)
}

pub fn recent_history(root: &Path, since_midnight: bool) -> Result<Vec<Commit>> {
    let output = git(
        root,
        &[
            "log",
            "--no-show-signature",
            "-100",
            "-z",
            if since_midnight {
                "--since=midnight"
            } else {
                "--no-decorate"
            },
            "--date=format-local:%Y-%m-%d",
            "--format=%H%x00%cd%x00%s",
            "--",
            ".",
        ],
        1 << 20,
    )?;
    let log = String::from_utf8_lossy(&output);
    let mut entries = log.split_terminator('\0');
    let mut commits = Vec::new();
    while let Some(id) = entries.next() {
        ensure!(
            id.len() >= 10 && id.bytes().all(|c| c.is_ascii_hexdigit()),
            "Bad commit identifier"
        );
        let date = entries.next().context("Missing commit date")?;
        let subject = entries.next().context("Missing commit subject")?;
        commits.push(Commit {
            id: id.into(),
            date: date.into(),
            subject: subject.escape_debug().to_string(),
        });
    }
    Ok(commits)
}

#[derive(Default, Debug)]
pub struct Detail {
    pub effects: Vec<crate::reader::review::Change>,
    pub symbols: Vec<(char, String)>,
    pub dependencies: Vec<(char, String)>,
    pub packages: Vec<(char, String)>,
    pub map: Vec<MapRow>,
    pub added_lines: Option<Vec<usize>>,
    pub patch: Vec<String>,
}

#[derive(Debug)]
pub struct MapRow {
    pub kind: &'static str,
    pub name: String,
    pub status: char,
    pub before: Vec<usize>,
    pub after: Vec<usize>,
}

#[derive(Default)]
struct Sites<'a> {
    lines: Vec<usize>,
    bodies: Vec<&'a str>,
}

type Facts<'a> = BTreeMap<(&'static str, String), Sites<'a>>;

fn facts<'a>(path: &str, src: &'a str) -> Facts<'a> {
    let lang = crate::walk::lang_of(Path::new(path));
    let (symbols, calls, imports) = crate::pipeline::extract_symbols(path, &lang, src);
    let mut map = Facts::new();
    let mut offsets = vec![0];
    offsets.extend(src.match_indices('\n').map(|(i, _)| i + 1));
    for s in symbols {
        let name = match s.container {
            Some(c) => format!("{c}::{}", s.name),
            None => s.name,
        };
        let start = offsets
            .get(s.start_line.saturating_sub(1))
            .copied()
            .unwrap_or(src.len());
        let end = offsets.get(s.end_line).copied().unwrap_or(src.len());
        let sites = map.entry(("Definition", name)).or_default();
        sites.lines.push(s.start_line);
        sites
            .bodies
            .push(src.get(start..end).unwrap_or("").trim_end_matches('\n'));
    }
    for call in calls {
        let name = format!(
            "{} calls {}",
            call.enclosing.as_deref().unwrap_or("module"),
            call.callee
        );
        map.entry(("Call", name)).or_default().lines.push(call.line);
    }
    for import in imports {
        map.entry(("Import", import.target))
            .or_default()
            .lines
            .push(0);
    }
    map
}

fn align<'a>(mut old: Facts<'a>, mut new: Facts<'a>) -> Vec<MapRow> {
    let keys = old
        .keys()
        .chain(new.keys())
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let mut rows = Vec::with_capacity(keys.len());
    let mut changed = std::collections::BTreeSet::new();
    for key in keys {
        let a = old.remove(&key).unwrap_or_default();
        let b = new.remove(&key).unwrap_or_default();
        let status = if a.lines.is_empty() {
            '+'
        } else if b.lines.is_empty() {
            '-'
        } else if a.bodies != b.bodies || a.lines.len() != b.lines.len() {
            '~'
        } else {
            ' '
        };
        if key.0 == "Definition" && status != ' ' {
            changed.insert(key.1.rsplit("::").next().unwrap().to_owned());
        }
        rows.push(MapRow {
            kind: key.0,
            name: key.1,
            status,
            before: a.lines,
            after: b.lines,
        });
    }
    // Static names only. A matching caller/callee may point to a different overload.
    for row in &mut rows {
        if row.kind == "Call"
            && row.status == ' '
            && row.name.split(" calls ").any(|s| changed.contains(s))
        {
            row.status = '?';
        }
    }
    rows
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
        let map = align(facts(old_path, &before), facts(&change.path, &after));
        let changed = |kind| {
            let mut items = map
                .iter()
                .filter(|r| r.kind == kind && matches!(r.status, '+' | '-' | '~'))
                .map(|r| (r.status, r.name.clone()))
                .collect::<Vec<_>>();
            items.sort_by_key(|(status, _)| *status == '+');
            items
        };
        let patch: Vec<String> = if change.status == '?' {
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
            effects: crate::reader::review::compare(&change.path, &before, &after),
            symbols: changed("Definition"),
            dependencies: changed("Import"),
            packages: packages::compare(
                old_path,
                (!matches!(change.status, 'A' | '?')).then_some(before.as_str()),
                &change.path,
                (change.status != 'D').then_some(after.as_str()),
            ),
            map,
            added_lines: hits::additions(&patch),
            patch,
        })
    }
}

/// A recording can describe a specific snapshot only. Verify the selected
/// buffer independently of the working tree, including unsaved edits.
pub fn matches_revision(root: &Path, revision: &str, path: &str, text: &str) -> bool {
    matches!(revision.len(), 40 | 64)
        && revision.bytes().all(|c| c.is_ascii_hexdigit())
        && source(root, Some(revision), path).is_ok_and(|blob| blob == text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn alignment_ignores_moves_and_labels_possible_neighbor_calls() {
        let rows = align(
            facts("a.py", "def a(): return b()\ndef b(): return 1\n"),
            facts("a.py", "\ndef a(): return b()\ndef b(): return c()\n"),
        );
        let find = |name| rows.iter().find(|r| r.name == name).unwrap();
        assert_eq!(find("a").status, ' ');
        assert_eq!(find("b").status, '~');
        assert_eq!(find("a calls b").status, '?');
        assert_eq!(find("a calls b").after, vec![2]);
        assert_eq!(find("b calls c").status, '+');
    }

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
        assert_eq!(project_prefix(&sub).as_deref(), Some("part/"));
        assert_eq!(project_prefix(&root).as_deref(), Some(""));
        let initial = compare(&sub, "HEAD", Target::Staged).unwrap();
        assert!(initial.head.is_none());
        assert_eq!(initial.architecture(&sub).unwrap().files, [0, 1]);
        assert_eq!(initial.changes[0].path, "-a b.py");
        assert_eq!(
            initial.detail(&sub, 0).unwrap().symbols,
            vec![('+', "run".to_string())]
        );
        run(&["commit", "-qm", "one"]);
        let first = revision(&root, "HEAD").unwrap();
        let stamp = crate::reader::version("import sys\ndef run(): return 1\n");
        run(&[
            "remote",
            "add",
            "origin",
            "git@github.com:owner/project.git",
        ]);
        let share = |n, text| selection_link(&sub, &first, "-a b.py", n, text);
        assert_eq!(
            share(2, None).unwrap(),
            format!("https://github.com/owner/project/blob/{first}/part/-a%20b.py#L2")
        );
        assert!(share(3, None).is_err());
        assert!(share(1, Some("unsaved")).is_err());
        assert!(selection_link(&sub, &first, "../other", 1, None).is_err());
        let rows = line_history(&sub, "-a b.py", 2, stamp).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, first);
        assert_eq!(rows[0].subject, "one");
        assert!(line_history(&sub, "-a b.py", 2, 0).is_err());
        assert!(line_history(&sub, "-a b.py", 3, stamp).is_err());
        assert!(line_history(&sub, "../other", 1, stamp).is_err());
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
        let log = history(&sub).unwrap();
        let activity = activity::read(&sub, &log[0].id, false).unwrap();
        assert_eq!(activity.commits, 2);
        assert!(activity
            .files
            .iter()
            .any(|f| f.path == "x.py" && f.added == 2));
        assert!(activity::read(&sub, "--all", false).is_err());
        assert_eq!(log.len(), 2);
        assert_eq!(log[1].id, first);
        assert_eq!(log[0].subject, "two");
        let today = recent_history(&sub, true).unwrap();
        assert!(today
            .iter()
            .all(|c| log.iter().any(|entry| entry.id == c.id)));
        assert_eq!(today.first().map(|c| &c.id), Some(&log[0].id));
        let history = compare(&root, &first, Target::Revision("main".into())).unwrap();
        assert_eq!(history.changes.len(), 1);
        assert_eq!(history.architecture(&root).unwrap().files, [1, 1]);
        assert_eq!(history.changes[0].status, 'R');
        assert!(compare(&sub, "--help", Target::Worktree).is_err());
        fs::remove_file(root.join("part/x.py")).unwrap();
        let deleted = compare(&sub, "HEAD", Target::Worktree).unwrap();
        assert_eq!(deleted.changes[1].status, 'D');
        assert_eq!(deleted.detail(&sub, 1).unwrap().symbols[0].0, '-');
        assert_eq!(index, fs::read(root.join(".git/index")).unwrap());
        fs::write(sub.join("x.py"), "import y\ndef run(): return cost()\n").unwrap();
        fs::write(sub.join("y.py"), "def cost(): return 1\n").unwrap();
        fs::write(
            sub.join("test_order.py"),
            "def test_price(): return run()\n",
        )
        .unwrap();
        run(&["add", "part/x.py", "part/y.py", "part/test_order.py"]);
        run(&["commit", "-qm", "three"]);
        let rev = revision(&sub, "HEAD").unwrap();
        let diff = compare(&sub, "HEAD^", Target::Revision(rev.clone())).unwrap();
        let data = "SF:x.py\nDA:1,2\nDA:2,0\nBRDA:1,0,0,1\nBRDA:1,0,1,0\nBRDA:9,0,0,-\nend_of_record\nSF:../x.py\nDA:2,9\nend_of_record";
        let measured = crate::coverage::lcov_for_review(data, &diff).unwrap();
        assert_eq!(measured.unmatched, 1);
        let review = diff.checklist_with_coverage(&sub, "", Some((&measured, &rev)));
        let counts = |path: &str| {
            review
                .files
                .iter()
                .find(|f| f.path == path)
                .unwrap()
                .added_coverage
                .as_ref()
                .unwrap()
        };
        assert_eq!(counts("x.py").hit, 1);
        assert_eq!(counts("x.py").zero_lines, [2]);
        assert_eq!(counts("x.py").missing_branch_lines, [1]);
        let b = counts("x.py").branches.unwrap();
        assert_eq!((b.taken, b.zero, b.block_unreached), (1, 1, 0));
        assert!(counts("y.py").branches.is_none());
        assert!(review.markdown().contains("Zero hits on target lines 2."));
        assert_eq!(counts("y.py").unmeasured, 1);
        let stale = diff.checklist_with_coverage(&sub, "", Some((&measured, &first)));
        assert!(stale.files.iter().all(|f| f.added_coverage.is_none()));
        fs::write(sub.join("x.py"), "import y\ndef run(): return 3\n").unwrap();
        fs::write(sub.join("y.py"), "import x\ndef cost(): return 1\n").unwrap();
        let before = fs::read(root.join(".git/index")).unwrap();
        let comparison = compare(&sub, "HEAD", Target::Worktree).unwrap();
        let report = comparison.architecture(&sub).unwrap();
        assert_eq!(report.files, [3, 3]);
        assert_eq!(report.nodes["x.py"].status, '~');
        assert_eq!(report.nodes["test_order.py"].status, '?');
        assert_eq!(report.nodes["x.py"].incoming.len(), 2);
        assert_eq!(
            report.links[report.nodes["test_order.py"].outgoing[0]].to,
            "x.py"
        );
        assert_eq!(report.cycles, vec![vec!["x.py", "y.py"]]);
        assert_eq!(report.cycle_links(0).len(), 2);
        assert_eq!(report.former[0].0, "x.py");
        assert_eq!(report.former[0].1, 2);
        let witness = report.witness("test_order.py");
        assert_eq!(witness.len(), 1);
        assert_eq!(
            report.links[witness[0]].after.as_ref().unwrap().first_call,
            Some(1)
        );
        assert!(comparison.excerpt(&sub, true, "x.py", Some(2)).unwrap()[1]
            .1
            .contains("cost"));
        assert!(
            !comparison.excerpt(&sub, false, "x.py", Some(2)).unwrap()[1]
                .1
                .contains("cost")
        );
        assert!(comparison.excerpt(&sub, false, "../outside", None).is_err());
        assert_eq!(report.lost, vec![("y.py".into(), "cost".into(), 2)]);
        assert_eq!(
            report.affected,
            vec![("test_order.py".into(), "x.py".into(), 1)]
        );
        assert!(report
            .links
            .iter()
            .any(|r| r.status == '+' && r.from == "y.py" && r.to == "x.py"));
        assert!(report
            .links
            .iter()
            .any(|r| r.status == '~' && r.from == "x.py" && r.to == "y.py"));
        assert_eq!(before, fs::read(root.join(".git/index")).unwrap());
        run(&["add", "part/x.py", "part/y.py"]);
        fs::remove_file(sub.join("y.py")).unwrap();
        let staged = compare(&sub, "HEAD", Target::Staged)
            .unwrap()
            .architecture(&sub)
            .unwrap();
        assert_eq!(staged.cycles, report.cycles);
        let disk = compare(&sub, "HEAD", Target::Worktree)
            .unwrap()
            .architecture(&sub)
            .unwrap();
        assert!(disk.cycles.is_empty());
        assert_eq!(disk.nodes["y.py"].status, '-');
        assert!(disk.links.iter().any(|r| r.status == '-' && r.to == "y.py"));

        let manifest = sub.join("package.json");
        fs::write(&manifest, r#"{"dependencies":{"shipping":"1"}}"#).unwrap();
        run(&["add", "part/package.json"]);
        fs::write(&manifest, r#"{"dependencies":{"basket":"2"}}"#).unwrap();
        let report = |target| {
            compare(&sub, "HEAD", target)
                .unwrap()
                .checklist(&sub, "shipping")
        };
        let staged = report(Target::Staged);
        let lead = staged.requirements[0].leads[0];
        assert_eq!(staged.files[lead].path, "package.json");
        assert!(staged.markdown().contains("+ Package shipping"));
        let disk = report(Target::Worktree);
        assert!(disk.requirements[0].leads.is_empty());
        assert!(disk.markdown().contains("+ Package basket"));
        let composer = sub.join("composer.json");
        fs::write(&composer, r#"{"require":{"vendor/cart":"^1"}}"#).unwrap();
        run(&["add", "part/composer.json"]);
        let staged = report(Target::Staged);
        assert!(staged
            .markdown()
            .contains("+ Package vendor/cart (require)"));
        fs::remove_dir_all(root).unwrap();
    }
}
