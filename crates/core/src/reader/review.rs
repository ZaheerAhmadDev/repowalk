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
// Only match declarations with stable names. A same-named method in a
// different class or impl must never become the "after" half of a change.
fn declared_name(n: super::Node, src: &str) -> Option<String> {
    let id = super::field(n, "name").or_else(|| {
        let parent = n.parent()?;
        if !matches!(
            parent.kind(),
            "variable_declarator" | "public_field_definition" | "field_definition"
        ) || super::field(parent, "value") != Some(n)
        {
            return None;
        }
        super::field(parent, "name")
    })?;
    let mut names = vec![super::raw(id, src)];
    for scope in super::parents(n).skip(1) {
        let key = match scope.kind() {
            "impl_item" => "type",
            "class_definition" | "class_declaration" | "trait_item" | "mod_item" => "name",
            _ if super::calls::function(scope) => "name",
            _ => continue,
        };
        names.push(super::raw(super::field(scope, key)?, src));
        if names.len() > 8 {
            return None;
        }
    }
    if names.iter().any(|s| s.len() > 160) {
        return None;
    }
    names.reverse();
    Some(names.join("::"))
}

fn declaration(out: &mut Observations, doc: &Document, n: super::Node, name: &str, src: &str) {
    let Some(body) = super::field(n, "body") else {
        return;
    };
    let start = n
        .parent()
        .filter(|p| p.kind() == "export_statement")
        .unwrap_or(n)
        .start_byte();
    let Some(header) = src.get(start..body.start_byte()).map(str::trim) else {
        return;
    };
    if header.is_empty() || header.len() > 400 {
        return;
    }
    out.entry((name.into(), "Declaration".into(), String::new()))
        .or_default()
        .push(Observation {
            line: doc.line(start),
            guards: header.into(),
        });
    let Some(params) = super::field(n, "parameters") else {
        return;
    };
    for param in super::children(params).take(64) {
        if !matches!(
            param.kind(),
            "default_parameter"
                | "typed_default_parameter"
                | "assignment_pattern"
                | "required_parameter"
                | "optional_parameter"
        ) {
            continue;
        }
        let Some(id) = ["name", "left", "pattern"]
            .into_iter()
            .find_map(|key| super::field(param, key))
        else {
            continue;
        };
        let Some(value) = super::field(param, "value").or_else(|| super::field(param, "right"))
        else {
            continue;
        };
        if id.kind() != "identifier" {
            continue;
        }
        out.entry((
            name.into(),
            "Parameter default".into(),
            super::raw(id, src).into(),
        ))
        .or_default()
        .push(Observation {
            line: doc.line(value.start_byte()),
            guards: super::raw(value, src).into(),
        });
    }
}

fn capture(path: &str, src: &str) -> (Observations, bool) {
    let mut out = Observations::new();
    let doc = Document::parse(path, src);
    let Some(tree) = doc.tree.as_ref() else {
        return (out, false);
    };
    let mut walk = tree.root_node().walk();
    let mut budget = 500;
    let mut partial = tree.root_node().has_error();
    loop {
        let n = walk.node();
        if super::calls::function(n) {
            if let Some(name) = declared_name(n, src) {
                if budget == 0 {
                    return (out, true);
                }
                budget -= 1;
                declaration(&mut out, &doc, n, &name, src);
                let Report {
                    effects, truncated, ..
                } = doc.report(src, n.start_byte());
                partial |= truncated;
                for site in effects {
                    if budget == 0 {
                        return (out, true);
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
                    out.entry((name.clone(), site.label.into(), text.into()))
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
                return (out, partial);
            }
        }
    }
}

pub fn compare(path: &str, before: &str, after: &str) -> Vec<Change> {
    let (mut old, partial_before) = capture(path, before);
    let (mut new, partial_after) = capture(path, after);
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
        if (a.is_empty() && partial_before) || (b.is_empty() && partial_after) {
            continue;
        }
        // Added and removed declarations already appear in the symbol diff.
        if kind == "Declaration" && (a.is_empty() || b.is_empty()) {
            continue;
        }
        if a.len() > 1
            || b.len() > 1
            || a.first().map(|v| &v.guards) == b.first().map(|v| &v.guards)
        {
            continue;
        }
        out.push(Change {
            title: if text.is_empty() {
                format!("{fun} · {kind}")
            } else {
                format!("{fun} · {kind} · {text}")
            },
            before: a.first().map(|v| v.line),
            after: b.first().map(|v| v.line),
            previous: a.first().map_or("Absent".into(), |v| v.guards.clone()),
            current: b.first().map_or("Absent".into(), |v| v.guards.clone()),
        });
    }
    if partial_before || partial_after {
        let message = |partial| {
            if partial {
                "Parse or scan limit. Inspect the patch."
            } else {
                "Within scan limits"
            }
            .to_owned()
        };
        out.push(Change {
            title: "Partial static comparison".into(),
            before: None,
            after: None,
            previous: message(partial_before),
            current: message(partial_after),
        });
    }
    out.sort_by_key(|c| {
        (
            c.before.is_some() || c.after.is_some(),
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
    fn exhausted_scan_cannot_imply_a_removed_call() {
        let src = "function run(){save();}";
        let after = format!("{}{}", "function noop(){}\n".repeat(501), src);
        let rows = compare("a.js", src, &after);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Partial static comparison");
    }
    #[test]
    fn identifies_defaults_and_keeps_methods_scoped() {
        for (path, src) in [
            ("a.py","class A:\n    def load(self, limit: int = 10): return limit\nclass B:\n    def load(self, limit=10): return limit"),
            ("a.ts","class A { load(limit: number = 10) { return limit; } } class B { load(limit = 10){ return limit; } }"),
            ("a.js","class A { load(limit = 10) { return limit; } } class B { load(limit = 10){ return limit; } }"),
        ] {
            let rows=compare(path,src,&src.replacen("10","20",1));
            assert!(rows.iter().any(|r|r.title=="A::load · Parameter default · limit" && r.previous=="10" && r.current=="20"),"{path}: {rows:?}");
            assert!(!rows.iter().any(|r| r.title.contains("B::")));
        }
        let rows = compare(
            "a.ts",
            "const pay = (n=1) => { if (ok) save(n); };",
            "const pay = (n=2) => { save(n); };",
        );
        assert!(
            rows.iter().any(|r| r.title.contains("pay · Call · save")),
            "{rows:?}"
        );
        let rows = compare("a.rs", "pub fn read(n: u32) {}", "fn read(n: u64) {}");
        assert!(rows
            .iter()
            .any(|r| r.title == "read · Declaration" && r.previous.starts_with("pub fn")));
    }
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
