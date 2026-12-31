//! Review intent against *changed* source. Matches are leads, never proof.
use super::{Comparison, Target};
use serde::Serialize;
use std::{collections::BTreeSet, fmt::Write, path::Path};

#[derive(Default, Debug, Serialize)]
pub struct Evidence {
    pub file: usize,
    pub path: String,
    pub status: char,
    pub test: bool,
    pub findings: Vec<String>,
    pub unavailable: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_coverage: Option<AddedCoverage>,
}

#[derive(Debug, Serialize)]
pub struct AddedCoverage {
    pub hit: usize,
    pub zero: usize,
    pub unmeasured: usize,
    pub zero_lines: Vec<usize>,
    pub omitted_zero_lines: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branches: Option<crate::coverage::Branches>,
    pub missing_branch_lines: Vec<usize>,
    pub omitted_branch_lines: usize,
}
#[derive(Debug, Serialize)]
pub struct Requirement {
    pub request: String,
    pub possible_prohibition: bool,
    pub leads: Vec<usize>,
    /// First matching finding per lead. None means only the path matched.
    pub finding_indices: Vec<Option<usize>>,
}
#[derive(Debug, Serialize)]
pub struct Review {
    pub base: String,
    pub target: String,
    pub requirements: Vec<Requirement>,
    pub files: Vec<Evidence>,
    pub omitted: usize,
    pub truncated_prompt: bool,
}
// Keep conjunctions such as "never log and export secrets" together.
// Split only explicit contrasts, semicolons and new negative instructions.
fn clauses(line: &str) -> impl Iterator<Item = &str> {
    static BREAK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?i)(?:;\s+|,?\s+but\s+|(?:,\s+|\s+and\s+|\.\s+)((?:do not|don['’]t|never|avoid|must not|should not)\b))").unwrap()
    });
    let mut start = 0;
    BREAK
        .captures_iter(line)
        .map(move |m| {
            let sep = m.get(0).unwrap();
            (sep.start(), m.get(1).map_or(sep.end(), |v| v.start()))
        })
        .chain(std::iter::once((line.len(), line.len())))
        .map(move |(end, next)| {
            let clause = &line[start..end];
            start = next;
            clause.trim()
        })
        .filter(|s| !s.is_empty())
}
fn possible_prohibition(request: &str) -> bool {
    let normalized = request.to_lowercase().replace('’', "'");
    normalized
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .any(|word| {
            matches!(
                word,
                "no" | "not" | "never" | "avoid" | "without" | "cannot"
            ) || word.ends_with("n't")
        })
}
fn words(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|s| {
            s.len() > 2
                && !matches!(
                    s.as_str(),
                    "add"
                        | "the"
                        | "and"
                        | "for"
                        | "from"
                        | "with"
                        | "that"
                        | "this"
                        | "new"
                        | "file"
                        | "test"
                        | "tests"
                        | "src"
                        | "remove"
                        | "implement"
                        | "update"
                        | "please"
                        | "should"
                        | "change"
                        | "only"
                        | "not"
                        | "avoid"
                        | "never"
                        | "without"
                        | "cannot"
                        | "must"
                        | "don"
                )
        })
        .collect()
}
fn brief(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(200).collect()
}
fn literal(s: &str) -> String {
    format!(
        "<code>{}</code>",
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace(['\r', '\n'], " ")
            .replace('@', "&#64;")
    )
}
impl Comparison {
    pub fn checklist(&self, root: &Path, prompt: &str) -> Review {
        self.checklist_with_coverage(root, prompt, None)
    }

    pub fn checklist_with_coverage(
        &self,
        root: &Path,
        prompt: &str,
        run: Option<(&crate::coverage::Coverage, &str)>,
    ) -> Review {
        let mut files = Vec::new();
        for (file, c) in self.changes.iter().take(80).enumerate() {
            let mut e = Evidence {
                file,
                path: c.path.clone(),
                status: c.status,
                test: crate::walk::test_path(&c.path),
                ..Default::default()
            };
            match self.detail(root, file) {
                Err(err) => e.unavailable = Some(brief(&err.to_string())),
                Ok(d) => {
                    if let (Some((coverage, rev)), Some(lines)) = (run, &d.added_lines) {
                        let hits =
                            super::hits::evidence(&self.target, &c.path, lines, coverage, rev);
                        e.added_coverage = hits.map(|hits| AddedCoverage {
                            branches: (hits.branches.total() > 0).then_some(hits.branches),
                            omitted_branch_lines: hits
                                .missing_branch_lines
                                .len()
                                .saturating_sub(100),
                            missing_branch_lines: hits
                                .missing_branch_lines
                                .into_iter()
                                .take(100)
                                .collect(),
                            hit: hits.hit,
                            zero: hits.zero,
                            unmeasured: hits.unknown,
                            zero_lines: hits
                                .records
                                .iter()
                                .filter(|(_, rows)| rows.iter().all(|row| row.hits == 0))
                                .map(|(&line, _)| line)
                                .take(100)
                                .collect(),
                            omitted_zero_lines: hits.zero.saturating_sub(100),
                        });
                    }
                    for (sign, name) in d.packages {
                        e.findings.push(format!("{sign} Package {}", brief(&name)));
                    }
                    for (sign, name) in d.dependencies {
                        e.findings.push(format!("{sign} Import {}", brief(&name)));
                    }
                    for change in d.effects {
                        let pos =
                            |n: Option<usize>| n.map_or_else(String::new, |l| format!("L{l} "));
                        e.findings.push(format!(
                            "{} · {}{} → {}{}",
                            brief(&change.title),
                            pos(change.before),
                            brief(&change.previous),
                            pos(change.after),
                            brief(&change.current)
                        ));
                    }
                    for (sign, name) in d.symbols {
                        e.findings
                            .push(format!("{sign} Definition {}", brief(&name)));
                    }
                    if e.findings.len() > 60 {
                        e.findings.truncate(60);
                        e.findings
                            .push("Further changes omitted. Inspect the complete patch.".into());
                    }
                }
            }
            files.push(e);
        }
        Review::new(self, files, prompt)
    }
}
impl Review {
    fn new(c: &Comparison, files: Vec<Evidence>, prompt: &str) -> Self {
        let keys: Vec<_> = files
            .iter()
            .map(|e| {
                (
                    words(&e.path),
                    e.findings
                        .iter()
                        .map(|text| words(text))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let mut lines = prompt.lines().flat_map(clauses);
        let mut truncated_prompt = false;
        let requirements = lines
            .by_ref()
            .take(32)
            .map(|line| {
                let request = brief(line);
                truncated_prompt |= request != line;
                let tokens = words(&request);
                let (leads, finding_indices) = keys
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (path, findings))| {
                        let index = findings.iter().position(|key| !key.is_disjoint(&tokens));
                        (index.is_some() || !path.is_disjoint(&tokens)).then_some((i, index))
                    })
                    .unzip();
                Requirement {
                    possible_prohibition: possible_prohibition(line),
                    request,
                    leads,
                    finding_indices,
                }
            })
            .collect();
        Self {
            base: c.base.clone(),
            target: match &c.target {
                Target::Revision(r) => r.clone(),
                Target::Staged => "Staged".into(),
                Target::Worktree => "Working tree".into(),
            },
            requirements,
            omitted: c.changes.len().saturating_sub(files.len()),
            files,
            truncated_prompt: truncated_prompt || lines.next().is_some(),
        }
    }
    pub fn linked(&self, i: usize) -> bool {
        self.requirements.iter().any(|r| r.leads.contains(&i))
    }
    pub fn markdown(&self) -> String {
        let mut s=format!("# Change review\n\n{} → {}\n\n{} files inspected · {} omitted · {} changed test paths\n\nKeyword matches suggest where to look. They cannot establish intent or correctness. Changed test paths alone do not show which lines ran.\n",literal(&self.base),literal(&self.target),self.files.len(),self.omitted,self.files.iter().filter(|e|e.test).count());
        if self.truncated_prompt {
            s.push_str("\nSome requirements were shortened or omitted.\n");
        }
        for r in &self.requirements {
            let _ = writeln!(s, "\n- [ ] {}", literal(&r.request));
            if r.possible_prohibition {
                s.push_str("  - Possible prohibition. Check for conflicting changes, including removals. A missing match does not rule out a conflict.\n");
            }
            if r.leads.is_empty() {
                s.push_str("  - No keyword match. Check manually.\n");
            }
            for (&i, index) in r.leads.iter().zip(&r.finding_indices) {
                let file = &self.files[i];
                let reason =
                    index.map_or_else(|| "Path match only".into(), |j| literal(&file.findings[j]));
                let _ = writeln!(s, "  - {} · {reason}", literal(&file.path));
            }
        }
        for (i, e) in self.files.iter().enumerate() {
            let _ = writeln!(s, "\n## {} {}\n", e.status, literal(&e.path));
            if !self.requirements.is_empty() && !self.linked(i) {
                s.push_str(
                    "Check scope. No requirement matched this path or its indexed changes.\n\n",
                );
            }
            if let Some(c) = &e.added_coverage {
                let _ = writeln!(
                    s,
                    "Added lines · {} hit · {} measured at zero · {} unmeasured\n",
                    c.hit, c.zero, c.unmeasured
                );
                if let Some(b) = c.branches {
                    let _ = writeln!(s, "Reported branches on added lines · {} taken · {} zero · {} block unreached\n", b.taken, b.zero, b.block_unreached);
                    if !c.missing_branch_lines.is_empty() {
                        let _ = writeln!(s, "Check branch outcomes on target lines {:?} ({} additional lines omitted).\n",c.missing_branch_lines,c.omitted_branch_lines);
                    }
                }
                if !c.zero_lines.is_empty() {
                    let lines = c
                        .zero_lines
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let _ = writeln!(s, "Zero hits on target lines {lines}.\n");
                }
                if c.omitted_zero_lines > 0 {
                    let _ = writeln!(s, "{} more zero-hit lines omitted.\n", c.omitted_zero_lines);
                }
            }
            if let Some(reason) = &e.unavailable {
                let _ = writeln!(s, "Unavailable · {}", literal(reason));
            } else if e.findings.is_empty() {
                s.push_str("No aligned findings. Inspect the patch.\n");
            }
            for finding in &e.findings {
                let _ = writeln!(s, "- {}", literal(finding));
            }
        }
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_intent_keeps_matching_evidence_with_its_own_clause() {
        let c = Comparison {
            base: "a".into(),
            target: Target::Staged,
            head: None,
            changes: vec![],
        };
        let r = Review::new(
            &c,
            vec![Evidence {
                path: "order.rs".into(),
                findings: vec!["+ Definition tax".into(), "+ Definition <shipping>".into()],
                ..Default::default()
            }],
            "Add shipping, but do not change tax; update order and never log credentials",
        );
        assert_eq!(
            r.requirements
                .iter()
                .map(|r| r.possible_prohibition)
                .collect::<Vec<_>>(),
            [false, true, false, true]
        );
        assert_eq!(r.requirements[0].finding_indices, [Some(1)]);
        assert_eq!(r.requirements[1].finding_indices, [Some(0)]);
        assert_eq!(r.requirements[2].finding_indices, [None]);
        assert!(r.requirements[3].leads.is_empty());
        assert!(r
            .markdown()
            .contains("order.rs</code> · <code>+ Definition &lt;shipping&gt;"));
        assert_eq!(clauses("Never log and export secrets").count(), 1);
        assert_eq!(clauses("Keep café. Don’t log it").count(), 2);
        assert!(Review::new(&c, vec![], &"add x; ".repeat(33)).truncated_prompt);
    }
    #[test]
    fn negative_constraints_are_questions_even_without_leads() {
        let c = Comparison {
            base: "a".into(),
            target: Target::Staged,
            head: None,
            changes: vec![],
        };
        let r = Review::new(
            &c,
            vec![Evidence {
                path: "never/logging.rs".into(),
                ..Default::default()
            }],
            "Never log secrets\nDon’t remove logging\nNotify the team",
        );
        assert!(r.requirements[0].possible_prohibition);
        assert!(r.requirements[0].leads.is_empty());
        assert!(r.requirements[1].possible_prohibition);
        assert_eq!(r.requirements[1].leads, vec![0]);
        assert!(!r.requirements[2].possible_prohibition);
        assert_eq!(r.markdown().matches("Possible prohibition").count(), 2);
        assert!(possible_prohibition("MUST NOT delete"));
        assert!(possible_prohibition("shouldn't fail"));
        assert!(!possible_prohibition("update notifications"));
    }
    #[test]
    fn checklist_does_not_certify_requests_or_hide_unmatched_paths() {
        let c = Comparison {
            base: "a".into(),
            target: Target::Worktree,
            head: None,
            changes: vec![],
        };
        let r = Review::new(
            &c,
            vec![
                Evidence {
                    path: "src/order.py".into(),
                    findings: vec!["+ Definition shipping_fee".into()],
                    ..Default::default()
                },
                Evidence {
                    path: "app/<other>.rs".into(),
                    ..Default::default()
                },
            ],
            "Add shipping\nEmail a receipt",
        );
        assert_eq!(r.requirements[0].leads, vec![0]);
        assert!(r.requirements[1].leads.is_empty());
        let md = r.markdown();
        assert!(md.contains("Check scope") && md.contains("&lt;other&gt;") && !md.contains("[x]"));
    }
}
