//! One-hop expression dependencies. A transformation is not an identity edge.
use super::{
    facts::{is_local, visit},
    *,
};
pub(super) fn links(root: Node, sites: &[Site]) -> Vec<Site> {
    let mut out = Vec::new();
    for s in sites.iter().take(64) {
        let Some(id) = root.named_descendant_for_byte_range(s.range.start, s.range.end) else {
            continue;
        };
        for n in parents(id).skip(1) {
            let (left, right) = match n.kind() {
                "variable_declarator" => (field(n, "name"), field(n, "value")),
                "let_declaration" => (field(n, "pattern"), field(n, "value")),
                "assignment" | "assignment_expression" => (field(n, "left"), field(n, "right")),
                "block" | "statement_block" | "parameters" | "formal_parameters" => break,
                _ => continue,
            };
            let (Some(lhs), Some(rhs)) = (left, right) else {
                break;
            };
            if lhs.kind() != "identifier" {
                break;
            }
            if lhs == id {
                for input in visit(rhs, 256).into_iter().filter(|n| is_local(*n)) {
                    if input
                        .parent()
                        .is_some_and(|p| field(p, "function") == Some(input))
                    {
                        continue;
                    }
                    out.push(Site {
                        range: input.byte_range(),
                        label: "Input to this value",
                    });
                }
            } else if rhs.byte_range().contains(&id.start_byte())
                && id.parent().is_none_or(|p| field(p, "function") != Some(id))
            {
                out.push(Site {
                    range: lhs.byte_range(),
                    label: "Contributes to",
                });
            }
            break;
        }
    }
    out.sort_by_key(|s| s.range.start);
    out.dedup_by_key(|s| s.range.start);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renamed_checkout_amount() {
        for (path, src) in [
            (
                "a.ts",
                "function pay(amount:number){const due=discount(amount); send(due);}",
            ),
            (
                "a.js",
                "function pay(amount){const due=discount(amount); send(due);}",
            ),
            (
                "a.py",
                "def pay(amount):\n    due = discount(amount)\n    send(due)",
            ),
            (
                "a.rs",
                "fn pay(amount:usize){let due=discount(amount);send(due);}",
            ),
        ] {
            let d = Document::parse(path, src);
            let inputs = d.report(src, src.rfind("due").unwrap()).transfers;
            assert_eq!(inputs.len(), 1, "{path}");
            assert_eq!(&src[inputs[0].range.clone()], "amount");
            let out = d.report(src, src.find("amount").unwrap()).transfers;
            assert_eq!(&src[out[0].range.clone()], "due", "{path}");
        }
    }
}
