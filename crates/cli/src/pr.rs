//! Offline two-endpoint review. Metadata never supplies commands or repository paths.
use anyhow::{ensure, Context, Result};
use repowalk_core::changes::{compare, Target};
use serde_json::{json, Value};
use std::{io::Read, path::Path};

fn read(path: &Path) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    ensure!(path.is_file(), "Expected a regular report file");
    let file = std::fs::File::open(path)?;
    file.take(2_097_153).read_to_end(&mut data)?;
    ensure!(data.len() <= 2_097_152, "Metadata exceeds 2 MiB");
    Ok(data)
}

fn endpoints(event: &Value) -> Result<(&str, &str)> {
    let pr = event.get("pull_request").unwrap_or(event);
    let sha = |side: &str| {
        pr[side]["sha"]
            .as_str()
            .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .context("Expected a full GitHub base and head commit ID")
    };
    Ok((sha("base")?, sha("head")?))
}

fn totals(run: Value, target: &str) -> Result<Value> {
    ensure!(
        run["revision"].as_str() == Some(target),
        "Test revision must match the pull request head"
    );
    let mut counts = json!({"revision": target});
    for field in ["passed", "failed", "skipped"] {
        counts[field] = json!(run[field].as_u64().context("Invalid test counts")?);
    }
    Ok(counts)
}

pub fn run(
    root: &Path,
    metadata: &Path,
    tests: Option<&Path>,
    lcov: Option<(&Path, &str)>,
) -> Result<()> {
    let event = serde_json::from_slice(&read(metadata)?)?;
    let (base, head) = endpoints(&event)?;
    let head = head.to_ascii_lowercase();
    let tests = tests
        .map(|path| totals(serde_json::from_slice(&read(path)?)?, &head))
        .transpose()?;
    let comparison = compare(root, base, Target::Revision(head.clone()))?;
    let expected = Target::Revision(head.clone());
    ensure!(
        comparison.base == base.to_ascii_lowercase() && comparison.target == expected,
        "Local revisions differ from the supplied endpoints"
    );
    let coverage = if let Some((path, revision)) = lcov {
        ensure!(revision == head, "Coverage revision must match the PR head");
        let text = String::from_utf8(read(path)?)?;
        Some(repowalk_core::coverage::lcov_for_review(
            &text,
            &comparison,
        )?)
    } else {
        None
    };
    let run = coverage.as_ref().map(|c| (c, head.as_str()));
    let review = comparison.checklist_with_coverage(root, "", run);
    let report = json!({
        "schema": 1,
        "pull_request": event.get("pull_request").unwrap_or(&event)["number"].as_u64(),
        "comparison": "base tip to head tip, not a merge-base diff",
        "review": review,
        "reported_tests": tests,
        "coverage": coverage.map(|c| json!({
            "revision": head,
            "unmatched_path_records": c.unmatched,
            "limits": "Only added lines with available patches are counted. Missing evidence is unknown."
        })),
        "limits": "User-supplied counts are unverified. No tests executed. Changed test paths do not establish coverage."
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_full_revisions_only() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let pr = json!({"base":{"sha":base},"head":{"sha":head}});
        let event = json!({"pull_request":pr});
        assert_eq!(endpoints(&event).unwrap(), (base.as_str(), head.as_str()));
        assert_eq!(endpoints(&pr).unwrap(), endpoints(&event).unwrap());
        for bad in ["HEAD", "--help", "../path", &"g".repeat(40)] {
            let invalid = json!({"base":{"sha":base},"head":{"sha":bad}});
            assert!(endpoints(&invalid).is_err());
        }
    }

    #[test]
    fn rejects_stale_or_invalid_test_counts() {
        let mut run = json!({"revision":"a","passed":3,"failed":1,"skipped":0});
        assert!(totals(run.clone(), "b").is_err());
        assert_eq!(totals(run.clone(), "a").unwrap()["failed"], 1);
        run["passed"] = json!(-1);
        assert!(totals(run, "a").is_err());
    }
}
