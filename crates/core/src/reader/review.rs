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
                    let guards = super::facts::guards(node)
                        .iter()
                        .take(12)
                        .map(|s| {
                            format!(
                                "{} · {}",
                                s.label,
                                src[s.range.clone()].chars().take(120).collect::<String>()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" / ");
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
