//! Candidate lifecycle of a single local binding between direct assignments.
//! Source order is not execution order. Guards are evidence, not predictions.
use super::{facts, field, raw, Document, Node, Site};

#[derive(Clone, Debug)]
pub struct Event {
    pub site: Site,
    pub conditions: Vec<Site>,
}

fn role(n: Node, src: &str, site: &Site) -> Option<(&'static str, bool)> {
    let p = n.parent()?;
    let assigned =
        matches!(p.kind(), "assignment" | "assignment_expression") && field(p, "left") == Some(n);
    let init = matches!(p.kind(), "variable_declarator" | "let_declaration")
        && field(p, "name").or_else(|| field(p, "pattern")) == Some(n);
    if assigned || init {
        let value = field(p, if assigned { "right" } else { "value" });
        let label = match value.map(|v| v.kind()) {
            Some(
                "new_expression" | "object" | "struct_expression" | "dictionary" | "list" | "array",
            ) => "Created locally",
            Some("call" | "call_expression") => "Bound from call",
            Some(_) => "Assigned",
            None => "Declared",
        };
        return Some((label, true));
    }
    if site.writes_member() {
        return Some((site.label, false));
    }
    let label = match p.kind() {
        "return_statement" | "return_expression" => "Returned to caller",
        "arguments" | "argument_list" => {
            let target = p
                .parent()
                .and_then(|call| field(call, "function"))
                .map(|f| raw(f, src));
            if matches!(target, Some("drop" | "free" | "close" | "dispose")) {
                "Possible release"
            } else {
                "Passed to call"
            }
        }
        "attribute" | "member_expression" | "field_expression"
            if site.label == "Method call · mutation unknown" =>
        {
            let key = ["field", "attribute", "property"]
                .iter()
                .find_map(|k| field(p, k))
                .map(|f| raw(f, src));
            if matches!(
                key,
                Some("close" | "dispose" | "destroy" | "release" | "shutdown" | "end")
            ) {
                "Possible release"
            } else {
                "Method call · mutation unknown"
            }
        }
        "assignment" | "assignment_expression" if field(p, "right") == Some(n) => {
            "Copied or shared"
        }
        "let_declaration" | "variable_declarator" if field(p, "value") == Some(n) => {
            "Copied or shared"
        }
        _ if site.label == "Binding" => "Binding",
        _ => return None,
    };
    Some((label, false))
}
impl Document {
    pub(super) fn lifecycle(&self, src: &str, uses: &[Site], selected: usize) -> Vec<Event> {
        let mut events = Vec::new();
        for site in uses.iter().take(150) {
            let Some(n) = self.node(site.range.start) else {
                continue;
            };
            let Some((label, boundary)) = role(n, src, site) else {
                continue;
            };
            if boundary {
                if site.range.start > selected {
                    break;
                }
                events.clear();
            }
            events.push(Event {
                site: Site {
                    range: site.range.clone(),
                    label,
                },
                conditions: facts::guards(n),
            });
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_separates_reassignment_and_conditional_cleanup() {
        let src="def f(ok):\n    x = open_resource()\n    if ok:\n        x.live = True\n        send(x)\n        x.close()\n    x = other()\n    return x\n";
        let doc = Document::parse("a.py", src);
        let report = doc.report(src, src.find("x.live").unwrap());
        let events = &report.lifecycle;
        assert_eq!(
            events.iter().map(|e| e.site.label).collect::<Vec<_>>(),
            [
                "Bound from call",
                "Field or index write",
                "Passed to call",
                "Possible release"
            ]
        );
        assert_eq!(events[3].conditions.len(), 1);
        let later = doc.report(src, src.rfind('x').unwrap());
        assert_eq!(later.lifecycle.len(), 2);
        assert_eq!(later.lifecycle[1].site.label, "Returned to caller");
    }
}
