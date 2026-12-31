//! Join imported LCOV to the target side of a single Git patch.
use super::Target;
use crate::coverage::{Coverage, Measurement};
use std::collections::BTreeMap;

/// Ignore headers, deletions and Git's no-newline marker. Multiple file
/// records cannot safely be attributed to a single selected path.
pub(super) fn additions(patch: &[String]) -> Option<Vec<usize>> {
    let mut added = Vec::new();
    let mut next = None;
    let mut seen_file = false;
    for line in patch {
        if line.starts_with("diff --git ") {
            if seen_file {
                return None;
            }
            seen_file = true;
        } else if line.starts_with("@@ ") {
            let target = line.split_whitespace().nth(2)?.strip_prefix('+')?;
            let start = target.split(',').next()?.parse::<usize>().ok()?;
            next = Some(start);
        } else if let Some(n) = next {
            match line.as_bytes().first() {
                Some(b'+') => {
                    added.push(n);
                    next = n.checked_add(1);
                }
                Some(b' ') => next = n.checked_add(1),
                Some(b'-' | b'\\') => {}
                _ => return None,
            }
        }
    }
    Some(added)
}

pub struct Evidence<'a> {
    pub records: BTreeMap<usize, Vec<&'a Measurement>>,
    pub branches: crate::coverage::Branches,
    pub missing_branch_lines: Vec<usize>,
    pub hit: usize,
    pub zero: usize,
    pub unknown: usize,
}

pub fn evidence<'a>(
    target: &Target,
    path: &str,
    added: &[usize],
    coverage: &'a Coverage,
    revision: &str,
) -> Option<Evidence<'a>> {
    let Target::Revision(commit) = target else {
        return None;
    };
    if !matches!(commit.len(), 40 | 64)
        || !commit.bytes().all(|b| b.is_ascii_hexdigit())
        || commit != revision.trim()
    {
        return None;
    }
    let mut records = BTreeMap::<usize, Vec<_>>::new();
    for m in coverage.files.get(path).into_iter().flatten() {
        if added.binary_search(&m.line).is_ok() {
            records.entry(m.line).or_default().push(m);
        }
    }
    let hit = records
        .values()
        .filter(|ms| ms.iter().any(|m| m.hits > 0))
        .count();
    let mut branches = crate::coverage::Branches::default();
    let mut missing_branch_lines = Vec::new();
    for (&line, counts) in coverage.branches.get(path).into_iter().flatten() {
        if added.binary_search(&line).is_ok() {
            branches.taken += counts.taken;
            branches.zero += counts.zero;
            branches.block_unreached += counts.block_unreached;
            if counts.taken < counts.total() {
                missing_branch_lines.push(line);
            }
        }
    }
    Some(Evidence {
        branches,
        missing_branch_lines,
        hit,
        zero: records.len() - hit,
        unknown: added.len() - records.len(),
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_target_additions_across_hunks_and_ignores_headers() {
        let patch = "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,3 +1,4 @@\n context\n-old\n+new\n+++n\n tail\n@@ -9 +10 @@\n-old\n\\ No newline at end of file\n+last";
        let mut lines: Vec<_> = patch.lines().map(str::to_owned).collect();
        assert_eq!(additions(&lines).unwrap(), [2, 3, 10]);
        lines.push("diff --git a/b b/b".into());
        assert!(additions(&lines).is_none());
    }

    #[test]
    fn separates_unmeasured_lines_and_gates_hits_on_the_selected_revision() {
        let id = "a".repeat(40);
        let target = Target::Revision(id.clone());
        let mut coverage = Coverage::default();
        let records = coverage.files.entry("a.py".into()).or_default();
        for (line, hits) in [(1, 9), (2, 0), (2, 3), (3, 0)] {
            records.push(Measurement {
                line,
                hits,
                test: Some("checkout".into()),
            });
        }
        let lines = [2, 3, 10];
        let check = |t: &Target, r: &str| evidence(t, "a.py", &lines, &coverage, r);
        let result = check(&target, &id).unwrap();
        assert_eq!((result.hit, result.zero, result.unknown), (1, 1, 1));
        assert_eq!(result.records[&2].len(), 2);
        assert!(!result.records.contains_key(&1));
        assert!(check(&target, &id[..8]).is_none());
        assert!(check(&Target::Staged, &id).is_none());
        assert!(check(&Target::Worktree, &id).is_none());
    }
}
