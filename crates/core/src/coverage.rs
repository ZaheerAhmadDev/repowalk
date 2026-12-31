//! LCOV line and branch records attach only to known paths. No report path is opened.
use crate::model::Index;
use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

#[derive(Default, Debug)]
pub struct Coverage {
    pub files: HashMap<String, Vec<Measurement>>,
    /// Individual valid DA and BRDA records rejected by the selected scope.
    pub unmatched: usize,
    pub branches: HashMap<String, BTreeMap<usize, Branches>>,
}

/// Counts of distinct provider branch identities, combined across test records.
#[derive(Default, Clone, Copy, Debug, serde::Serialize, PartialEq, Eq)]
pub struct Branches {
    pub taken: usize,
    pub zero: usize,
    pub block_unreached: usize,
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
enum Outcome {
    Unreached,
    Zero,
    Taken,
}

impl Branches {
    pub fn total(&self) -> usize {
        self.taken + self.zero + self.block_unreached
    }
}

#[derive(Debug)]
pub struct Measurement {
    pub line: usize,
    pub hits: u64,
    pub test: Option<Arc<str>>,
}

pub fn lcov(text: &str, idx: &Index) -> Result<Coverage> {
    let known: HashMap<_, _> = idx
        .files
        .iter()
        .map(|f| (f.path.as_str(), f.lines))
        .collect();
    parse(text, |path, n| {
        known.get(path).is_some_and(|&size| n <= size)
    })
}

/// Restrict the import to file paths from the selected comparison. Only the
/// subsequent intersection with target-side additions establishes a line hit.
pub fn lcov_for_review(text: &str, comparison: &crate::changes::Comparison) -> Result<Coverage> {
    let paths: std::collections::HashSet<_> = comparison
        .changes
        .iter()
        .take(80)
        .map(|file| file.path.as_str())
        .collect();
    parse(text, |path, _| paths.contains(path))
}

fn parse(text: &str, accept: impl Fn(&str, usize) -> bool) -> Result<Coverage> {
    ensure!(text.len() <= 2_097_152, "Coverage exceeds 2 MiB.");
    let mut result = Coverage::default();
    let mut test = None;
    let mut source = None;
    let mut grouped = BTreeMap::new();
    let mut outcomes = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("TN:") {
            ensure!(
                source.is_none() && name.len() <= 160 && !name.chars().any(char::is_control),
                "Invalid LCOV test label."
            );
            test = (!name.is_empty()).then(|| Arc::<str>::from(name));
        } else if let Some(path) = line.strip_prefix("SF:") {
            ensure!(
                source.is_none() && !path.is_empty(),
                "Expected a new LCOV source record."
            );
            let path = path.strip_prefix("./").unwrap_or(path);
            source = Some(path);
        } else if let Some(data) = line.strip_prefix("DA:") {
            let path = source.context("Missing LCOV source.")?;
            let mut fields = data.split(',');
            let n = fields
                .next()
                .context("Missing line number")?
                .parse::<usize>()?;
            let hits = fields
                .next()
                .context("Missing execution count")?
                .parse::<u64>()?;
            ensure!(n > 0, "Expected one-based LCOV line numbers.");
            if !accept(path, n) {
                result.unmatched += 1;
                continue;
            }
            let count = grouped.entry((path, n, test.clone())).or_insert(0u64);
            *count = count.checked_add(hits).context("Line count overflow")?;
        } else if let Some(data) = line.strip_prefix("BRDA:") {
            let path = source.context("Missing LCOV source.")?;
            // coverage.py uses descriptive branch identifiers. The count is last.
            let (key, value) = data.rsplit_once(',').context("Missing branch count")?;
            let mut parts = key.splitn(3, ',');
            let n = parts
                .next()
                .context("Missing branch line")?
                .parse::<usize>()?;
            let block = parts.next().context("Missing branch block")?;
            let branch = parts.next().context("Missing branch ID")?;
            ensure!(
                n > 0 && !block.is_empty() && !branch.is_empty(),
                "Invalid LCOV branch identity."
            );
            let outcome = match value {
                "-" => Outcome::Unreached,
                s if s.parse::<u64>()? == 0 => Outcome::Zero,
                _ => Outcome::Taken,
            };
            if !accept(path, n) {
                result.unmatched += 1;
                continue;
            }
            let entry = outcomes.entry((path, n, block, branch)).or_insert(outcome);
            *entry = (*entry).max(outcome);
        } else if line == "end_of_record" {
            ensure!(source.take().is_some(), "Unexpected end of LCOV record.");
        }
    }
    ensure!(source.is_none(), "Incomplete LCOV record.");
    ensure!(
        !grouped.is_empty() || !outcomes.is_empty(),
        "No measured lines matched. Use repository-relative SF paths."
    );
    for ((path, line, test), hits) in grouped {
        if !result.files.contains_key(path) {
            result.files.insert(path.to_owned(), vec![]);
        }
        result
            .files
            .get_mut(path)
            .unwrap()
            .push(Measurement { line, hits, test });
    }
    for ((path, line, _, _), outcome) in outcomes {
        if !result.branches.contains_key(path) {
            result.branches.insert(path.to_owned(), BTreeMap::new());
        }
        let counts = result
            .branches
            .get_mut(path)
            .unwrap()
            .entry(line)
            .or_default();
        match outcome {
            Outcome::Unreached => counts.block_unreached += 1,
            Outcome::Zero => counts.zero += 1,
            Outcome::Taken => counts.taken += 1,
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branches_merge_by_identity_and_keep_unknowns_separate() {
        let report = "TN:one
SF:a.py
BRDA:2,0,jump to line 3,-
BRDA:2,0,b,0
BRDA:2,1,b,-
BRDA:6,1,x,5
end_of_record
TN:two
SF:a.py
BRDA:2,0,jump to line 3,1
BRDA:2,0,b,-
end_of_record";
        let c = parse(report, |_, n| n < 5).unwrap();
        assert_eq!(c.unmatched, 1);
        assert_eq!(c.branches["a.py"].len(), 1);
        assert_eq!(
            c.branches["a.py"][&2],
            Branches {
                taken: 1,
                zero: 1,
                block_unreached: 1
            }
        );
        assert!(c.files.is_empty());
        for bad in ["1,2,3", "1,2,3,-1", "0,2,3,2", "1,,3,1", "1,0,,1"] {
            assert!(parse(
                &format!("SF:a.py\nDA:1,1\nBRDA:{bad}\nend_of_record"),
                |_, _| true
            )
            .is_err());
        }
    }
    #[test]
    fn unmatched_branches_are_counted_before_grouping_but_cannot_supply_coverage() {
        let outside = "SF:outside.py\nBRDA:4,0,0,1\nBRDA:4,0,0,-\nDA:4,1\nend_of_record";
        let accept = |file: &str, _: usize| file == "a.py";
        let report = format!("SF:a.py\nDA:1,1\nend_of_record\n{outside}");
        let c = parse(&report, accept).unwrap();
        assert_eq!(c.unmatched, 3);
        assert!(c.branches.is_empty());
        assert_eq!(c.files.len(), 1);
        assert!(parse("SF:other.py\nBRDA:4,0,0,1\nend_of_record", accept).is_err());
        assert!(parse(&report.replace("4,0,0,1", "4,0,0,bad"), accept).is_err());
    }

    #[test]
    fn line_counts_are_scoped_and_unmatched_paths_never_resolve_by_suffix() {
        let mut idx = Index::new(".");
        idx.files.push(crate::model::FileEntry {
            path: "lib/a.ts".into(),
            lines: 3,
            lang: "typescript".into(),
            is_entrypoint: false,
            mtime: 0,
        });
        let input="TN:one\nSF:./lib/a.ts\nDA:1,2\nDA:1,3,checksum\nDA:3,0\nDA:4,6\nend_of_record\nTN:two\nSF:lib/a.ts\nDA:1,1\nend_of_record\nSF:../lib/a.ts\nDA:1,4\nend_of_record";
        let c = lcov(input, &idx).unwrap();
        assert_eq!(c.unmatched, 2);
        let rows = &c.files["lib/a.ts"];
        assert_eq!(rows.iter().map(|v| v.hits).collect::<Vec<_>>(), [5, 1, 0]);
        assert_eq!(rows[1].test.as_deref(), Some("two"));
        for bad in [
            "DA:1,4",
            "SF:lib/a.ts\nDA:1,0",
            "SF:lib/a.ts\nDA:0,2\nend_of_record",
            "SF:lib/a.ts\nDA:1,-2\nend_of_record",
            "SF:/lib/a.ts\nDA:1,7\nend_of_record",
        ] {
            assert!(lcov(bad, &idx).is_err());
        }
    }
}
