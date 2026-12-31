//! Bounded, source-ordered local slices. These are possible dependencies,
//! not a control-flow proof or a simulation of runtime state.
use super::{calls::function, facts, parents, transfers, Document};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Inputs,
    Outputs,
    Both,
}

#[derive(Default, Debug)]
pub struct Slice {
    pub lines: Vec<usize>,
    pub guards: BTreeSet<usize>,
    pub partial: bool,
}

// A simple replacement directly in the function body cuts the old
// dependency. Keep conditional, compound and self-referential writes.
fn replacement(id: super::Node, root: super::Node, src: &str) -> bool {
    let Some(assign) = id.parent() else {
        return false;
    };
    if !matches!(assign.kind(), "assignment" | "assignment_expression")
        || super::field(assign, "left") != Some(id)
        || assign.has_error()
    {
        return false;
    }
    let Some(stmt) = assign
        .parent()
        .filter(|n| n.kind() == "expression_statement")
    else {
        return false;
    };
    if stmt.parent() != super::field(root, "body") {
        return false;
    }
    let Some(rhs) = super::field(assign, "right") else {
        return false;
    };
    let text = super::raw(rhs, src);
    text.len() <= 2048 && !text.contains(super::raw(id, src))
}
impl Document {
    /// Test the exact syntax range, excluding strings, comments and longer names.
    pub fn is_local_name(&self, range: std::ops::Range<usize>) -> bool {
        self.node(range.start)
            .is_some_and(|n| n.byte_range() == range && facts::is_local(n))
    }

    pub fn local_slice(&self, src: &str, byte: usize, direction: Direction) -> Slice {
        let mut result = Slice::default();
        let Some(start) = self.node(byte).filter(|n| facts::is_local(*n)) else {
            return result;
        };
        let Some(root) = parents(start).find(|n| function(*n)) else {
            return result;
        };
        let nodes = facts::visit(root, 16000);
        result.partial = nodes.len() == 16000 || root.has_error();
        let mut lines = BTreeSet::from([self.line(byte)]);
        // Walk both directions independently. Following an input back out to
        // all of its consumers would introduce siblings of the selected value.
        for backwards in [true, false] {
            if direction != Direction::Both && backwards != (direction == Direction::Inputs) {
                continue;
            }
            let mut queue = VecDeque::from([start]);
            let mut seen = BTreeSet::from([start.start_byte()]);
            let mut remaining = 128;
            while let Some(token) = queue.pop_front() {
                let mut sites = facts::uses(&nodes, token, src);
                if sites.is_empty() {
                    result.partial = true;
                    continue;
                }
                let mut lower = 0;
                let mut upper = usize::MAX;
                for site in sites.iter().filter(|s| s.label == "Write") {
                    if self
                        .node(site.range.start)
                        .is_some_and(|n| replacement(n, root, src))
                    {
                        if site.range.start <= token.start_byte() {
                            lower = site.range.start;
                        } else {
                            upper = site.range.start;
                            break;
                        }
                    }
                }
                sites.retain(|s| {
                    if !(lower..upper).contains(&s.range.start) {
                        return false;
                    }
                    if backwards {
                        let write = s.writes_member() || matches!(s.label, "Binding" | "Write");
                        let at = token.start_byte();
                        s.range.start == at || (s.range.start < at && write)
                    } else {
                        s.range.start >= token.start_byte()
                    }
                });
                if sites.len() > remaining {
                    result.partial = true;
                    sites.truncate(remaining);
                }
                remaining -= sites.len();
                for site in &sites {
                    lines.insert(self.line(site.range.start));
                    if let Some(node) = self.node(site.range.start) {
                        for guard in facts::guards(node) {
                            result.guards.insert(self.line(guard.range.start));
                        }
                    }
                }
                let (links, limited) = transfers::bounded_links(root, &sites);
                result.partial |= limited;
                let wanted = if backwards {
                    transfers::INPUT
                } else {
                    transfers::OUTPUT
                };
                for link in links.into_iter().filter(|s| s.label == wanted) {
                    if seen.contains(&link.range.start) {
                        continue;
                    }
                    if seen.len() >= 32 || remaining == 0 {
                        result.partial = true;
                        break;
                    }
                    if let Some(next) = self.node(link.range.start) {
                        queue.push_back(next);
                        seen.insert(link.range.start);
                    }
                }
            }
        }
        lines.extend(&result.guards);
        result.lines = lines.into_iter().collect();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_transforms_without_pulling_in_sibling_consumers() {
        let src = "def pay(amount, ok):
    discount = amount * 2
    unrelated = amount + 1
    if ok:
        due = discount + 1
        receipt = save(due)
        return receipt";
        let doc = Document::parse("a.py", src);
        let at = src.find("due").unwrap();
        let inputs = doc.local_slice(src, at, Direction::Inputs);
        assert_eq!(inputs.lines, [1, 2, 4, 5]);
        assert_eq!(inputs.guards, BTreeSet::from([4]));
        let outputs = doc.local_slice(src, at, Direction::Outputs);
        assert_eq!(outputs.lines, [4, 5, 6, 7]);
        let both = doc.local_slice(src, at, Direction::Both);
        assert_eq!(both.lines, [1, 2, 4, 5, 6, 7]);
        assert!(!both.partial);
    }

    #[test]
    fn respects_shadowing_and_stops_at_the_function_boundary() {
        let src = "fn f(x: i32) {
    let y = x;
    { let y = 4; log(y); }
    log(y);
}
fn other(y: i32) { log(y); }";
        let doc = Document::parse("a.rs", src);
        let slice = doc.local_slice(src, src.find("y = x").unwrap(), Direction::Both);
        assert_eq!(slice.lines, [1, 2, 4]);
        assert!(doc.local_slice(src, 0, Direction::Both).lines.is_empty());
    }

    #[test]
    fn alias_slices_stop_at_unconditional_replacement_but_keep_alternative_inputs() {
        let src="def f(initial, fresh, ok):\n    fee = initial\n    alias = fee\n    fee = fresh\n    if ok:\n        fee = 0\n    send(fee)\n    save(alias)";
        let d = Document::parse("a.py", src);
        let old = d.local_slice(src, src.find("fee").unwrap(), Direction::Outputs);
        assert_eq!(old.lines, [2, 3, 8]);
        let current = d.local_slice(src, src.rfind("fee").unwrap(), Direction::Inputs);
        assert!(
            current.lines.contains(&4) && current.lines.contains(&6) && !current.lines.contains(&2),
            "{current:?}"
        );
        assert!(current.guards.contains(&5));
    }
    #[test]
    fn large_fan_out_is_visibly_bounded() {
        let src = format!("function f(x) {{\n{}}}", "send(x);\n".repeat(200));
        let doc = Document::parse("a.js", &src);
        let slice = doc.local_slice(&src, src.find('x').unwrap(), Direction::Outputs);
        assert!(slice.partial);
        assert!(slice.lines.len() <= 128);
    }
}
