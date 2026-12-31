//! Compare source-local effects and enclosing guard expressions on both sides
//! of a diff. Skip duplicate effects where a one-to-one alignment is unclear.
use super::{Document, Report};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Change {
    pub before: Option<usize>,
    pub after: Option<usize>,
    pub title: String,
    pub previous: String,
    pub current: String,
}
#[derive(Debug)]
struct Observation {
    line: usize,
    guards: String,
}
type Observations = BTreeMap<(String, String, String), Vec<Observation>>;
// A call moved into a handler or finally block has different conditions
// even when its arguments and surrounding if statements did not change.
fn exception_context(node: tree_sitter::Node) -> Vec<&'static str> {
    let mut labels = Vec::new();
    for child in super::parents(node) {
        let Some(parent) = child.parent() else { break };
        if super::calls::function(parent) {
            break;
        }
        if parent.kind() == "try_statement" {
            labels.push(match child.kind() {
                "catch_clause" | "except_clause" | "except_group_clause" => "Exception handler",
                "finally_clause" => "Finally block",
                "else_clause" => "Try completed normally",
                _ => "Try body",
            });
        }
    }
    labels.reverse();
    labels
}
fn capture(path: &str, src: &str) -> Observations {
    let mut out = Observations::new();
    let doc = Document::parse(path, src);
    let Some(tree) = doc.tree.as_ref() else {
        return out;
    };
    let mut walk = tree.root_node().walk();
    let mut budget = 500;
    loop {
        let n = walk.node();
        if super::calls::function(n) {
            if let Some(name) = super::field(n, "name") {
                let name = super::raw(name, src);
                let Report { effects, .. } = doc.report(src, n.start_byte());
                for site in effects {
                    if budget == 0 {
                        return out;
                    }
                    budget -= 1;
                    let Some(node) = doc.node(site.range.start) else {
                        continue;
                    };
                    let text = if site.label == "Decision" {
                        super::parents(node)
                            .find_map(|n| super::field(n, "condition"))
                            .map_or("", |n| super::raw(n, src))
                    } else {
                        &src[site.range.clone()]
                    };
                    if text.is_empty() || text.len() > 400 {
                        continue;
                    }
                    let mut guards = super::facts::guards(node)
                        .iter()
                        .take(12)
                        .map(|s| {
                            format!(
                                "{} · {}",
                                s.label,
                                src[s.range.clone()].chars().take(120).collect::<String>()
                            )
                        })
                        .collect::<Vec<_>>();
                    guards.extend(exception_context(node).into_iter().map(str::to_owned));
                    let guards = guards.join(" / ");
                    let guards = if guards.is_empty() {
                        "No enclosing guard found".into()
                    } else {
                        guards
                    };
                    out.entry((name.into(), site.label.into(), text.into()))
                        .or_default()
                        .push(Observation {
                            line: doc.line(site.range.start),
                            guards,
                        });
                }
            }
        }
        if walk.goto_first_child() {
            continue;
        }
        while !walk.goto_next_sibling() {
            if !walk.goto_parent() {
                return out;
            }
        }
    }
}

pub fn compare(path: &str, before: &str, after: &str) -> Vec<Change> {
    let mut old = capture(path, before);
    let mut new = capture(path, after);
    let mut out = Vec::new();
    for (fun, kind, text) in old
        .keys()
        .chain(new.keys())
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
    {
        let key = (fun.clone(), kind.clone(), text.clone());
        let a = old.remove(&key).unwrap_or_default();
        let b = new.remove(&key).unwrap_or_default();
        if a.len() > 1
            || b.len() > 1
            || a.first().map(|v| &v.guards) == b.first().map(|v| &v.guards)
        {
            continue;
        }
        out.push(Change {
            title: format!("{fun} · {kind} · {text}"),
            before: a.first().map(|v| v.line),
            after: b.first().map(|v| v.line),
            previous: a.first().map_or("Absent".into(), |v| v.guards.clone()),
            current: b.first().map_or("Absent".into(), |v| v.guards.clone()),
        });
    }
    out.sort_by_key(|c| {
        (
            c.before.is_none() || c.after.is_none(),
            c.after.or(c.before),
        )
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_early_return_and_exception_boundaries() {
        for (path, before, after) in [
            (
                "x.py",
                "def go():\n    if stop:\n        return\n    write()",
                "def go():\n    write()",
            ),
            (
                "x.js",
                "function go(){ if (stop) throw Error(); write(); }",
                "function go(){ write(); }",
            ),
        ] {
            let rows = compare(path, before, after);
            assert!(
                rows.iter().any(|r| r.title.contains("write()")
                    && r.previous.contains("Must be false")
                    && r.current == "No enclosing guard found"),
                "{rows:?}"
            );
        }
        let rows = compare(
            "x.py",
            "def go():\n    try:\n        write()\n    except Error:\n        pass",
            "def go():\n    try:\n        pass\n    except Error:\n        write()",
        );
        assert!(
            rows.iter()
                .any(|r| r.previous == "Try body" && r.current == "Exception handler"),
            "{rows:?}"
        );
        let rows = compare(
            "x.js",
            "function go(){try{write();}finally{}}",
            "function go(){try{}finally{write();}}",
        );
        assert!(
            rows.iter()
                .any(|r| r.previous == "Try body" && r.current == "Finally block"),
            "{rows:?}"
        );
    }
    #[test]
    fn catches_identical_write_moved_out_of_guard() {
        let a = "fn save(){if permitted { self.value = next; }}";
        let b = "fn save(){if permitted {} self.value = next; }";
        let rows = compare("store.rs", a, b);
        let row = rows
            .iter()
            .find(|r| r.title.contains("self.value"))
            .unwrap();
        assert!(row.previous.contains("permitted"));
        assert_eq!(row.current, "No enclosing guard found");
        assert!(compare("store.rs", a, a).is_empty());
    }
}
