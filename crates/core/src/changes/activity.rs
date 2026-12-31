//! Count path touches in one bounded, offline Git log. One bit per commit
//! makes co-change queries linear in paths, even for a large initial import.
use super::git;
use anyhow::{ensure, Context, Result};
use std::{collections::BTreeMap, path::Path};

#[derive(Default, Debug)]
pub struct Activity {
    pub commits: usize,
    pub files: Vec<File>,
}
#[derive(Default, Debug)]
pub struct File {
    pub path: String,
    pub added: usize,
    pub removed: usize,
    pub binary: usize,
    pub leading_author: usize,
    touches: u128,
}
impl File {
    pub fn commits(&self) -> u32 {
        self.touches.count_ones()
    }
}
impl Activity {
    pub fn together(&self, file: &File) -> Vec<(u32, &str)> {
        let mut pairs: Vec<_> = self
            .files
            .iter()
            .filter_map(|other| {
                let count = (file.touches & other.touches).count_ones();
                (other.path != file.path && count >= 2).then_some((count, other.path.as_str()))
            })
            .collect();
        pairs.sort_unstable_by_key(|&(count, path)| (std::cmp::Reverse(count), path));
        pairs.truncate(5);
        pairs
    }
}
pub fn read(root: &Path, revision: &str, since_midnight: bool) -> Result<Activity> {
    ensure!(
        matches!(revision.len(), 40 | 64) && revision.bytes().all(|b| b.is_ascii_hexdigit()),
        "Expected a commit ID"
    );
    let mut args = vec![
        "log",
        "--no-show-signature",
        "--no-ext-diff",
        "--no-textconv",
        "--no-renames",
        "--no-merges",
        "--relative",
        "-100",
        "-z",
        "--format=%x00%H%x00%ae",
        "--numstat",
    ];
    if since_midnight {
        args.push("--since=midnight");
    }
    args.extend([revision, "--", "."]);
    parse(&git(root, &args, 4 << 20)?)
}
fn parse(raw: &[u8]) -> Result<Activity> {
    let mut records = raw.split(|&b| b == 0).peekable();
    let mut authors = Vec::new();
    let mut files = BTreeMap::<&str, File>::new();
    while let Some(record) = records.next() {
        if record.is_empty() {
            if records.peek().is_none() {
                break;
            }
            let id = records.next().context("Missing revision")?;
            ensure!(
                matches!(id.len(), 40 | 64)
                    && id.iter().all(u8::is_ascii_hexdigit)
                    && authors.len() < 100,
                "Unexpected Git header"
            );
            authors.push(records.next().context("Missing author")?);
            continue;
        }
        ensure!(!authors.is_empty(), "Missing commit");
        let mut parts = std::str::from_utf8(record)
            .context("Non-UTF-8 Git path")?
            .trim_start_matches('\n')
            .splitn(3, '\t');
        let added = parts.next().unwrap();
        let removed = parts.next().context("Missing deletion count")?;
        let path = parts.next().context("Missing path")?;
        let file = files.entry(path).or_default();
        file.touches |= 1 << (authors.len() - 1);
        if (added, removed) == ("-", "-") {
            file.binary += 1;
        } else {
            file.added += added.parse::<u32>()? as usize;
            file.removed += removed.parse::<u32>()? as usize;
        }
    }
    let mut files: Vec<_> = files
        .into_iter()
        .map(|(path, mut file)| {
            file.path = path.to_owned();
            let mut counts = BTreeMap::new();
            let mut bits = file.touches;
            while bits != 0 {
                let email = authors[bits.trailing_zeros() as usize];
                if !email.is_empty() {
                    let n = counts.entry(email).or_insert(0usize);
                    *n += 1;
                    file.leading_author = file.leading_author.max(*n);
                }
                bits &= bits - 1;
            }
            file
        })
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse((f.commits(), f.added + f.removed)));
    Ok(Activity {
        commits: authors.len(),
        files,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_counts_touches_not_adjacency_and_keeps_paths() {
        let id = "a".repeat(40);
        let log=format!("\0{id}\0one\0\n1\t2\ta\0-\t-\tb\tname\0\0{id}\0one\0\n4\t0\ta\x001\t0\tb\tname\0\0{id}\0two\0\n0\t3\ta\0");
        let a = parse(log.as_bytes()).unwrap();
        let f = &a.files[0];
        assert_eq!(
            (a.commits, f.commits(), f.added, f.removed, f.leading_author),
            (3, 3, 5, 5, 2)
        );
        assert_eq!(a.together(f), [(2, "b\tname")]);
        assert_eq!(a.files[1].binary, 1);
        assert!(!format!("{a:?}").contains("one"));
        assert!(parse(b"invalid").is_err());
    }
}
