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
}
#[derive(Debug, Serialize)]
pub struct Requirement {
    pub request: String,
    pub possible_prohibition: bool,
    pub leads: Vec<usize>,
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
                let mut keys = words(&e.path);
                for text in &e.findings {
                    keys.extend(words(text));
                }
                keys
            })
            .collect();
        let mut lines = prompt.lines().map(str::trim).filter(|s| !s.is_empty());
        let mut truncated_prompt = false;
        let requirements = lines
            .by_ref()
            .take(32)
            .map(|line| {
                let request = brief(line);
                truncated_prompt |= request != line;
                let tokens = words(&request);
                let leads = keys
                    .iter()
                    .enumerate()
                    .filter_map(|(i, key)| (!key.is_disjoint(&tokens)).then_some(i))
                    .collect();
                Requirement {
                    possible_prohibition: possible_prohibition(line),
                    request,
                    leads,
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
            for i in &r.leads {
                let _ = writeln!(s, "  - {}", literal(&self.files[*i].path));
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
