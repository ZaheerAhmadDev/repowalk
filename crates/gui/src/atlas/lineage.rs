//! One-hop, bidirectional evidence from the immutable index. Restrict the
//! grammar to plain Python and JS/TS statements and uniquely identified bindings.
use super::{Catalog, Index, Kind};
use repowalk_core::{
    analysis::{Analysis, UseKind, VarKind},
    model::{Confidence, EdgeKind},
    syntax,
};
use std::collections::{BTreeMap, HashMap};

const LIMIT: usize = 25_000;

pub fn supported(file: &str) -> bool {
    matches!(
        file.rsplit_once('.').map(|(_, e)| e),
        Some("py" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs")
    )
}

// Only names and simple type annotations. Dropping a rest, default or
// destructured parameter would shift every following argument.
fn parameters(signature: &str) -> Option<Vec<&str>> {
    let (_, tail) = signature.split_once('(')?;
    let (params, _) = tail.split_once(')')?;
    let params = params.trim().trim_end_matches(',').trim();
    if params.is_empty() {
        return Some(Vec::new());
    }
    params
        .split(',')
        .map(|item| {
            let (name, annotation) = item.split_once(':').unwrap_or((item, ""));
            let name = name.trim();
            if name.is_empty()
                || matches!(name, "self" | "cls")
                || !name
                    .chars()
                    .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '$')
                || !annotation
                    .chars()
                    .all(|ch| ch.is_alphanumeric() || " _[].|".contains(ch))
            {
                return None;
            }
            Some(name)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Transfer {
    Argument(usize),
    Return(usize),
    Assignment,
}

#[derive(Debug, Clone, Copy)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub site: usize,
    pub kind: Transfer,
    pub confidence: Option<Confidence>,
}

#[derive(Default)]
pub struct Lineage {
    pub links: HashMap<usize, Vec<Link>>,
    pub limited: bool,
    count: usize,
}
impl Lineage {
    fn add(&mut self, link: Link) {
        if self.count >= LIMIT {
            self.limited = true;
            return;
        }
        if link.from == link.to {
            return;
        }
        self.count += 1;
        for id in [link.from, link.to] {
            self.links.entry(id).or_default().push(link);
        }
    }

    pub fn build(c: &Catalog, idx: &Index, a: &Analysis) -> Self {
        let mut graph = Self::default();
        let mut ids = HashMap::new();
        for (i, v) in a.variables.iter().enumerate() {
            if !supported(&v.file) {
                continue;
            }
            ids.entry(v.id.as_str())
                .and_modify(|id| *id = None)
                .or_insert(Some(i));
        }
        // One statement per line. Two calls, even to the same callee,
        // cannot be paired safely using line numbers alone.
        let mut calls = HashMap::new();
        for (i, e) in idx
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == EdgeKind::Call)
        {
            let Some((file, Some(line))) = c.location(idx, i) else {
                continue;
            };
            if !supported(file) {
                continue;
            }
            let dest = c.ids.get(&e.callee).filter(|_| c.resolved(i));
            calls
                .entry((file, line))
                .and_modify(|d| *d = None)
                .or_insert(dest.map(|&id| (id, e.confidence)));
        }
        let mut rows = BTreeMap::new();
        for (i, u) in a.uses.iter().enumerate() {
            if !matches!(u.kind, UseKind::VarRead | UseKind::VarWrite)
                || !supported(&u.file)
                || u.snippet.len() > 2048
            {
                continue;
            }
            let Some(&Some(id)) = ids.get(u.target.as_str()) else {
                continue;
            };
            if a.variables[id].file != u.file {
                continue;
            }
            let key = (u.file.as_str(), u.line);
            if rows.len() >= LIMIT && !rows.contains_key(&key) {
                graph.limited = true;
                continue;
            }
            rows.entry(key).or_insert_with(Vec::new).push((id, i));
        }
        let mut returns: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        let mut assigned = Vec::new();
        for ((file, line), refs) in rows {
            let src = a.uses[refs[0].1].snippet.trim();
            let python = file.ends_with(".py");
            let tree = if python {
                syntax::parse_python(src)
            } else {
                syntax::parse_script(syntax::script_kind(file), src)
            };
            let Some(tree) = tree else {
                continue;
            };
            let root = tree.root_node();
            if root.has_error() || root.named_child_count() != 1 {
                continue;
            }
            let Some(stmt) = root.named_child(0) else {
                continue;
            };
            let binding = |name: &str, kind| {
                let mut hits = refs
                    .iter()
                    .filter(|&&(id, j)| a.variables[id].name == name && a.uses[j].kind == kind);
                let first = *hits.next()?;
                hits.next().is_none().then_some(first)
            };
            if stmt.kind() == "return_statement" {
                if let Some(value) = stmt.named_child(0).filter(|n| n.kind() == "identifier") {
                    if let Some((id, _)) = binding(&src[value.byte_range()], UseKind::VarRead) {
                        let owner = &a.variables[id].enclosing;
                        if !owner.is_empty() {
                            returns.entry(owner).or_default().push((id, line));
                        }
                    }
                }
            }
            if !matches!(
                stmt.kind(),
                "expression_statement"
                    | "return_statement"
                    | "lexical_declaration"
                    | "variable_declaration"
            ) || stmt.named_child_count() != 1
            {
                continue;
            }
            let Some(mut expr) = stmt.named_child(0) else {
                continue;
            };
            let mut target = None;
            if matches!(
                expr.kind(),
                "assignment" | "assignment_expression" | "variable_declarator"
            ) {
                let declaration = expr.kind() == "variable_declarator";
                let Some(lhs) = expr
                    .child_by_field_name(if declaration { "name" } else { "left" })
                    .filter(|n| n.kind() == "identifier")
                else {
                    continue;
                };
                target = binding(&src[lhs.byte_range()], UseKind::VarWrite).map(|(id, _)| id);
                if declaration && target.is_none() {
                    let key = format!("{file}:{line}:{}", &src[lhs.byte_range()]);
                    target = ids.get(key.as_str()).copied().flatten();
                }
                let Some(rhs) =
                    expr.child_by_field_name(if declaration { "value" } else { "right" })
                else {
                    continue;
                };
                expr = rhs;
                if expr.kind() == "identifier" {
                    if let (Some(to), Some((from, _))) =
                        (target, binding(&src[expr.byte_range()], UseKind::VarRead))
                    {
                        graph.add(Link {
                            from,
                            to,
                            kind: Transfer::Assignment,
                            site: line,
                            confidence: None,
                        });
                    }
                }
            }
            if !matches!(expr.kind(), "call" | "call_expression") {
                continue;
            }
            let Some(&Some((dest, confidence))) = calls.get(&(file, line)) else {
                continue;
            };
            let Kind::Symbol(s) = c.nodes[dest].kind else {
                continue;
            };
            let sym = &idx.symbols[s];
            if !supported(&sym.file)
                || sym.file.ends_with(".py") != python
                || sym.container.is_some()
            {
                continue;
            }
            let Some(func) = expr.child_by_field_name("function") else {
                continue;
            };
            if !matches!(
                func.kind(),
                "identifier" | "attribute" | "member_expression"
            ) || src[func.byte_range()].rsplit('.').next() != Some(&sym.name)
            {
                continue;
            }
            let Some(args) = expr.child_by_field_name("arguments") else {
                continue;
            };
            let Some(params) = parameters(&sym.signature) else {
                continue;
            };
            if params.len() != args.named_child_count() {
                continue;
            }
            let mut cursor = args.walk();
            let arguments: Vec<_> = args.named_children(&mut cursor).collect();
            if arguments.iter().any(|n| {
                matches!(
                    n.kind(),
                    "keyword_argument" | "list_splat" | "dictionary_splat" | "spread_element"
                )
            }) {
                continue;
            }
            if let Some(to) = target.filter(|_| {
                !sym.signature.contains("async ") && !sym.signature.contains("function*")
            }) {
                assigned.push((sym.id.as_str(), to, line, confidence));
            }
            for (pos, (arg, param)) in arguments.iter().zip(params).enumerate() {
                if arg.kind() != "identifier" {
                    continue;
                }
                let Some((from, _)) = binding(&src[arg.byte_range()], UseKind::VarRead) else {
                    continue;
                };
                let key = format!("{}:{param}", sym.id);
                let Some(&Some(to)) = ids.get(key.as_str()) else {
                    continue;
                };
                if a.variables[to].kind == VarKind::Param && a.variables[to].enclosing == sym.id {
                    graph.add(Link {
                        from,
                        to,
                        site: line,
                        kind: Transfer::Argument(pos + 1),
                        confidence: Some(confidence),
                    });
                }
            }
        }
        for (owner, to, site, confidence) in assigned {
            if graph.count >= LIMIT {
                graph.limited = true;
                break;
            }
            for &(from, line) in returns
                .get(owner)
                .into_iter()
                .flatten()
                .take(LIMIT - graph.count + 1)
            {
                graph.add(Link {
                    from,
                    to,
                    site,
                    kind: Transfer::Return(line),
                    confidence: Some(confidence),
                });
            }
        }
        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_and_script_transfers_preserve_positions_and_skip_spreads() {
        assert_eq!(
            parameters("def run(x: str, count: int) -> bool"),
            Some(vec!["x", "count"])
        );
        assert_eq!(parameters("def run(x, *rest)"), None);
        assert_eq!(parameters("function run({ key }, y) {"), None);
        assert_eq!(parameters("function run(x: string = 'x') {"), None);
        for (ext, typed) in [("ts", ": string"), ("js", "")] {
            let root =
                std::env::temp_dir().join(format!("rw-transfer-{ext}-{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(root.join(format!("m.{ext}")),format!("function clean(input{typed}) {{\n  const copy = input;\n  return copy;\n}}\nfunction save(item{typed}) {{\n  const result = clean(item);\n  const unknown = clean(...item);\n  return result;\n}}\n")).unwrap();
            let (idx, a) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
            std::fs::remove_dir_all(root).unwrap();
            let graph = Lineage::build(&Catalog::build(&idx), &idx, &a);
            assert_eq!(
                graph.count, 3,
                "{ext}: {:?} {:?} {:?}",
                graph.links, a.variables, a.uses
            );
            assert!(!graph.links.values().flatten().any(|e| e.site == 7));
        }
    }

    #[test]
    fn assignment_argument_return_and_dynamic_gap() {
        let root = std::env::temp_dir().join(format!("rw-value-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("m.py"),"def normalize(value):\n    alias = value\n    return alias\n\ndef submit(item):\n    result = normalize(item)\n    other = normalize(value=item)\n    unknown = missing(item)\n    return normalize(result)\n").unwrap();
        let (idx, a) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
        std::fs::remove_dir_all(root).unwrap();
        let c = Catalog::build(&idx);
        let graph = Lineage::build(&c, &idx, &a);
        assert_eq!(graph.count, 4, "{:?}", graph.links);
        for (src, dst, kind) in [
            ("item", "value", Transfer::Argument(1)),
            ("value", "alias", Transfer::Assignment),
            ("result", "value", Transfer::Argument(1)),
            ("alias", "result", Transfer::Return(3)),
        ] {
            let id = |name: &str| a.variables.iter().position(|v| v.name == name).unwrap();
            for at in [src, dst] {
                assert!(graph.links[&id(at)]
                    .iter()
                    .any(|e| e.from == id(src) && e.to == id(dst) && e.kind == kind));
            }
        }
    }
}
