//! Offline two-endpoint review. Metadata never supplies commands or repository paths.
use anyhow::{ensure, Context, Result};
use repowalk_core::changes::pull_request::{endpoints, read};
use repowalk_core::changes::{compare, Target};
use serde_json::{json, Value};
use std::path::Path;

fn link(endpoint: &Value, prefix: &str, path: &str) -> Option<String> {
    let slug = endpoint["repo"]["full_name"].as_str()?;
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
    let sha = endpoint["sha"].as_str()?;
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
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

fn static_impact(a: &repowalk_core::changes::architecture::Report) -> Value {
    let paths:Vec<_>=a.affected.iter().take(50).map(|(file,changed,hops)|{
        let witness:Vec<_>=a.witness(file).into_iter().take(12).filter_map(|i|{
            let link=&a.links[i];
            let after=link.after.as_ref()?;
            Some(json!({"from":link.from,"to":link.to,"exact":after.exact,"inferred":after.inferred}))
        }).collect();
        json!({"file":file,"changed":changed,"hops":hops,"truncated":witness.len()<*hops,"witness":witness})
    }).collect();
    json!({"affected":a.affected.len(),"omitted":a.affected.len()-paths.len(),"unresolved_before":a.gaps[0],"unresolved_after":a.gaps[1],"paths":paths})
}

fn impact_markdown(data: &Value) -> String {
    use std::fmt::Write;
    let path = |v: &Value| {
        format!(
            "<code>{}</code>",
            v.as_str()
                .unwrap_or_default()
                .escape_debug()
                .to_string()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('@', "&#64;")
        )
    };
    let mut out=format!("## Possible impact\n\n{} affected test or entry-point paths · {} omitted · {} unresolved before / {} after. Counts describe static file links. No execution is implied.\n",data["affected"],data["omitted"],data["unresolved_before"],data["unresolved_after"]);
    for row in data["paths"].as_array().unwrap() {
        let _ = writeln!(
            out,
            "\n- {} → {} · {} hops",
            path(&row["file"]),
            path(&row["changed"]),
            row["hops"]
        );
        for pair in row["witness"].as_array().unwrap() {
            let _ = writeln!(
                out,
                "  - {} → {} · {} exact, {} inferred",
                path(&pair["from"]),
                path(&pair["to"]),
                pair["exact"],
                pair["inferred"]
            );
        }
        if row["truncated"] == true {
            out.push_str("  - Remaining links omitted.\n");
        }
    }
    out
}

pub fn run(
    root: &Path,
    metadata: &Path,
    impact: bool,
    tests: Option<&Path>,
    lcov: Option<(&Path, &str)>,
    markdown: bool,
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
    let impact = impact
        .then(|| comparison.architecture(root).map(|a| static_impact(&a)))
        .transpose()?;
    let run = coverage.as_ref().map(|c| (c, head.as_str()));
    let review = comparison.checklist_with_coverage(root, "", run);
    let pr = event.get("pull_request").unwrap_or(&event);
    let prefix = repowalk_core::changes::project_prefix(root);
    let links: Vec<_> = comparison
        .changes
        .iter()
        .take(review.files.len())
        .map(|change| {
            let previous = change.previous.as_deref().unwrap_or(&change.path);
            let before = prefix
                .as_deref()
                .filter(|_| change.status != 'A')
                .and_then(|dir| link(&pr["base"], dir, previous));
            let after = prefix
                .as_deref()
                .filter(|_| change.status != 'D')
                .and_then(|dir| link(&pr["head"], dir, &change.path));
            json!({"path": change.path, "before": before, "after": after})
        })
        .collect();
    if markdown {
        println!("{}", review.markdown());
        println!("## Evidence limits\n");
        println!("Direct comparison of the two tips. No tests executed by RepoWalk.\n");
        if let Some(run) = &tests {
            println!(
                "Reported at the head commit · {} passed · {} failed · {} skipped\n",
                run["passed"], run["failed"], run["skipped"]
            );
        } else {
            println!("No test totals supplied.\n");
        }
        if let Some(data) = &coverage {
            println!("LCOV revision supplied by the importer. File summaries cover only aligned additions. Missing measurements are unknown.\n");
            println!("{} records outside the reviewed paths.\n", data.unmatched);
        } else {
            println!("No LCOV supplied.\n");
        }
        if links
            .iter()
            .any(|l| l["before"].is_string() || l["after"].is_string())
        {
            println!("## Source links in file order\n");
            for (i, entry) in links.iter().enumerate() {
                let mut parts = Vec::new();
                for side in ["before", "after"] {
                    if let Some(url) = entry[side].as_str() {
                        parts.push(format!("[{side}]({url})"));
                    }
                }
                if !parts.is_empty() {
                    println!("- File {} · {}", i + 1, parts.join(" · "));
                }
            }
        }
        if let Some(data) = impact {
            println!("\n{}", impact_markdown(&data));
        }
        return Ok(());
    }
    let report = json!({
        "schema": 1,
        "pull_request": pr["number"].as_u64(),
        "source_links": links,
        "comparison": "base tip to head tip, not a merge-base diff",
        "review": review,
        "reported_tests": tests,
        "impact":impact,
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
    fn impact_markdown_preserves_counts_and_escapes_paths() {
        let link = json!({"from":"<a>","to":"x","exact":1,"inferred":3});
        let data = json!({"affected":1,"omitted":0,"unresolved_before":0,"unresolved_after":1,"paths":[{"file":"<a>","changed":"x","hops":1,"witness":[link]}]});
        let out = impact_markdown(&data);
        assert!(
            out.contains("1 exact, 3 inferred")
                && out.contains("&lt;a&gt;")
                && !out.contains("<a>")
        );
    }
    #[test]
    fn links_require_a_safe_slug_and_encode_git_paths() {
        let sha = "a".repeat(40);
        let mut end = json!({"sha":sha,"repo":{"full_name":"owner/fork"}});
        let url = link(&end, "src/", "a #π.py").unwrap();
        let expected = format!("https://github.com/owner/fork/blob/{sha}/src/a%20%23%CF%80.py");
        assert_eq!(url, expected);
        assert!(link(&end, "", "../a").is_none());
        for name in ["../repo", "owner/repo/path", "owner/repo?x", "user@site/a"] {
            end["repo"]["full_name"] = json!(name);
            assert!(link(&end, "", "a").is_none());
        }
        assert!(link(&Value::Null, "", "a").is_none());
    }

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
