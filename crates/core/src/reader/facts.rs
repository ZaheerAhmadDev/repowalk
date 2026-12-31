//! Structural evidence for a single selected expression. No repository code runs.
use super::{calls::function, *};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub range: Range<usize>,
    pub label: &'static str,
}
fn site(n: Node, label: &'static str) -> Site {
    Site {
        range: n.byte_range(),
        label,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub scope: Option<Range<usize>>,
    pub guards: Vec<Site>,
    pub effects: Vec<Site>,
    pub uses: Vec<Site>,
    pub lifecycle: Vec<lifecycle::Event>,
    pub transfers: Vec<Site>,
    pub call: Option<calls::Call>,
    pub levels: Vec<Range<usize>>,
    pub syntax: String,
    pub explanation: String,
    pub truncated: bool,
}

pub(super) fn visit<'t>(root: Node<'t>, limit: usize) -> Vec<Node<'t>> {
    let mut nodes = Vec::new();
    let mut walk = root.walk();
    loop {
        let n = walk.node();
        if n.is_named() {
            nodes.push(n)
        }
        if nodes.len() >= limit {
            break;
        }
        if (n == root || !function(n)) && walk.goto_first_child() {
            continue;
        }
        while !walk.goto_next_sibling() {
            if !walk.goto_parent() {
                return nodes;
            }
        }
    }
    nodes
}
fn exits(mut n: Node) -> bool {
    while matches!(
        n.kind(),
        "block" | "expression_statement" | "statement_block"
    ) {
        let Some(child) = children(n).last() else {
            return false;
        };
        n = child;
    }
    matches!(
        n.kind(),
        "return_expression"
            | "return_statement"
            | "throw_statement"
            | "raise_statement"
            | "break_expression"
            | "continue_expression"
            | "break_statement"
            | "continue_statement"
    )
}
pub(super) fn guards(n: Node) -> Vec<Site> {
    let mut out = Vec::new();
    for child in parents(n) {
        let Some(p) = child.parent() else { break };
        if function(p) {
            break;
        }
        match p.kind() {
            "if_statement"
            | "if_expression"
            | "conditional_expression"
            | "ternary_expression"
            | "while_expression"
            | "while_statement" => {
                if let Some(c) = field(p, "condition") {
                    if c != child {
                        out.push(site(
                            c,
                            if field(p, "alternative") == Some(child) {
                                "False branch"
                            } else {
                                "True branch"
                            },
                        ));
                    }
                }
            }
            "for_expression" | "for_statement" | "for_in_statement" | "match_arm"
            | "case_clause" => out.push(site(p, "Branch or iteration")),
            "block" | "statement_block" => {
                let mut prev = child.prev_named_sibling();
                while let Some(s) = prev {
                    let v = if s.kind() == "expression_statement" {
                        s.named_child(0).unwrap_or(s)
                    } else {
                        s
                    };
                    if matches!(v.kind(), "if_statement" | "if_expression")
                        && field(v, "alternative").is_none()
                        && field(v, "consequence").is_some_and(exits)
                    {
                        if let Some(c) = field(v, "condition") {
                            out.push(site(c, "Must be false to continue"))
                        }
                    }
                    prev = s.prev_named_sibling();
                }
            }
            _ => {}
        }
    }
    out.reverse();
    out
}

pub(super) fn declaration(n: Node) -> Option<Node> {
    for parent in parents(n).skip(1) {
        match parent.kind() {
            "parameter" | "required_parameter" | "optional_parameter" | "formal_parameters"
            | "parameters" | "typed_parameter" | "default_parameter" => return Some(parent),
            "let_declaration" | "variable_declarator" | "let_condition" | "for_expression" => {
                let pat = field(parent, "pattern").or_else(|| field(parent, "name"))?;
                return (pat.start_byte() <= n.start_byte() && n.end_byte() <= pat.end_byte())
                    .then_some(parent);
            }
            "tuple_pattern"
            | "tuple_struct_pattern"
            | "reference_pattern"
            | "mut_pattern"
            | "pattern_list" => {}
            _ => return None,
        }
    }
    None
}

pub(super) fn is_local(n: Node) -> bool {
    n.kind() == "identifier"
        && n.parent().is_none_or(|p| {
            !["field", "attribute", "property"]
                .iter()
                .any(|key| field(p, key) == Some(n))
        })
}

const MEMBER_WRITE: &str = "Field or index write";
const MEMBER_UPDATE: &str = "Field or index read and write";

impl Site {
    pub fn writes_member(&self) -> bool {
        matches!(self.label, MEMBER_WRITE | MEMBER_UPDATE)
    }
}

// Follow only the base operand. In cart.items[key].price = value, neither
// key nor value is the object being written through.
fn member_access(n: Node) -> Option<&'static str> {
    let mut access = n;
    while let Some(parent) = access.parent() {
        let base = match parent.kind() {
            "member_expression" | "subscript_expression" | "attribute" => field(parent, "object"),
            "field_expression" | "subscript" => field(parent, "value"),
            "index_expression" => parent.named_child(0),
            _ => break,
        };
        if base != Some(access) {
            break;
        }
        access = parent;
    }
    if access == n {
        return None;
    }
    let parent = access.parent()?;
    let target = field(parent, "left") == Some(access);
    Some(match parent.kind() {
        "assignment" | "assignment_expression" if target => MEMBER_WRITE,
        "compound_assignment_expr" | "augmented_assignment" if target => MEMBER_UPDATE,
        "augmented_assignment_expression" if target => MEMBER_UPDATE,
        "update_expression" => MEMBER_UPDATE,
        "call" | "call_expression" if field(parent, "function") == Some(access) => {
            "Method call · mutation unknown"
        }
        _ => "Field or index read",
    })
}

fn classify(n: Node) -> &'static str {
    if declaration(n).is_some() {
        return "Binding";
    }
    if let Some(label) = member_access(n) {
        return label;
    }
    for p in parents(n).skip(1) {
        match p.kind() {
            "assignment"
            | "assignment_expression"
            | "augmented_assignment"
            | "compound_assignment_expr" => {
                if field(p, "left") == Some(n) {
                    return "Write";
                }
                return "Input to assignment";
            }
            "return_statement" | "return_expression" => return "Returned",
            "arguments" | "argument_list" => return "Argument",
            "if_expression" | "if_statement" => return "Condition",
            "block" | "statement_block" => break,
            _ => {}
        }
    }
    "Read"
}

pub(super) fn uses(nodes: &[Node], selected: Node, src: &str) -> Vec<Site> {
    if !is_local(selected) {
        return vec![];
    }
    let names: Vec<_> = nodes
        .iter()
        .copied()
        .filter(|n| is_local(*n) && raw(*n, src) == raw(selected, src))
        .collect();
    // The binding of a Rust let starts after its initializer. Inner scopes
    // stop at the closing brace, even when the same name exists outside.
    let mut scopes = Vec::new();
    let mut groups = Vec::new();
    for n in names {
        let own = declaration(n);
        if let Some(decl) = own {
            let end = parents(decl)
                .find(|p| {
                    function(*p)
                        || matches!(p.kind(), "block" | "statement_block" | "if_expression")
                })
                .map_or(src.len(), |p| p.end_byte());
            let start = if decl.kind() == "let_declaration" {
                decl.end_byte()
            } else {
                n.start_byte()
            };
            scopes.push((start, end, n.start_byte()));
        }
        let key = own.map(|_| n.start_byte()).or_else(|| {
            scopes
                .iter()
                .rev()
                .find(|(start, end, _)| (*start..*end).contains(&n.start_byte()))
                .map(|s| s.2)
        });
        groups.push((n, key));
    }
    let Some((_, key)) = groups.iter().find(|(n, _)| *n == selected).copied() else {
        return vec![];
    };
    groups
        .into_iter()
        .filter(|(_, binding)| *binding == key)
        .map(|(n, _)| site(n, classify(n)))
        .collect()
}

impl Document {
    pub fn report(&self, src: &str, byte: usize) -> Report {
        let mut report = Report {
            levels: self.levels(src, byte),
            call: self.call(src, byte),
            ..Report::default()
        };
        let Some(token) = self.node(byte) else {
            return report;
        };
        report.syntax = token.kind().replace('_', " ");
        report.explanation = describe(self, src, &report, byte);
        report.guards = guards(token);
        let scope = parents(token).find(|n| function(*n));
        report.scope = scope.map(|n| n.byte_range());
        let root = scope.unwrap_or_else(|| parents(token).last().unwrap_or(token));
        let nodes = visit(root, 16000);
        report.truncated = nodes.len() >= 16000;
        report.uses = uses(&nodes, token, src);
        if report.uses.len() <= 150 {
            report.lifecycle = self.lifecycle(src, &report.uses, byte);
        }
        report.transfers = super::transfers::links(root, &report.uses);
        for n in nodes {
            let label = match n.kind() {
                "return_expression" | "return_statement" => "Return",
                "raise_statement" | "throw_statement" => "Error exit",
                "try_expression" => "Propagate error",
                "call" | "call_expression" => "Call",
                "assignment"
                | "assignment_expression"
                | "augmented_assignment"
                | "compound_assignment_expr"
                | "update_expression" => {
                    if field(n, "left").is_some_and(|l| {
                        matches!(
                            l.kind(),
                            "field_expression"
                                | "member_expression"
                                | "attribute"
                                | "subscript"
                                | "subscript_expression"
                                | "index_expression"
                        )
                    }) {
                        "Field or index write"
                    } else {
                        "Assignment"
                    }
                }
                "if_statement" | "if_expression" | "match_expression" | "switch_statement"
                | "while_statement" | "for_statement" | "for_expression" => "Decision",
                _ => continue,
            };
            report.effects.push(site(n, label));
        }
        report
    }
}

/// Explain the most specific operation backed by a syntax range.
pub(super) fn describe(doc: &Document, src: &str, report: &Report, byte: usize) -> String {
    let short = |s: &str| s.trim().chars().take(68).collect::<String>();
    if let Some(call) = &report.call {
        let argument = call.args.iter().position(|r| r.contains(&byte));
        if let Some(i) = argument {
            return format!(
                "Passes {} as argument {} to {}.",
                short(&src[call.args[i].clone()]),
                i + 1,
                call.name
            );
        }
        let on = call
            .receiver
            .as_deref()
            .map_or(String::new(), |r| format!(" on {}", short(r)));
        return format!(
            "Calls {}{} with {} argument{}.",
            short(&call.name),
            on,
            call.args.len(),
            if call.args.len() == 1 { "" } else { "s" }
        );
    }
    let Some(n) = doc.node(byte) else {
        return String::new();
    };
    for p in parents(n) {
        if function(p) {
            break;
        }
        let val = |key| field(p, key).map_or(String::new(), |node| short(raw(node, src)));
        match p.kind() {
            "assignment_expression" | "assignment" => {
                let target = val("left");
                let value = val("right");
                if !target.is_empty() && !value.is_empty() {
                    return format!("Assigns {value} to {target}.");
                }
            }
            "let_declaration" | "variable_declarator" => {
                let target = if p.kind() == "let_declaration" {
                    val("pattern")
                } else {
                    val("name")
                };
                if !target.is_empty() {
                    return format!("Introduces the local binding {target}.");
                }
            }
            "return_statement" | "return_expression" => {
                return "Exits the current function and returns control to the caller.".into()
            }
            "raise_statement" | "throw_statement" => {
                return "Raises an exception. A matching handler may intercept it.".into()
            }
            "if_statement" | "if_expression" => {
                return format!("Tests {} to select a branch.", val("condition"))
            }
            "block" | "statement_block" => break,
            _ => {}
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(path: &str, text: &str, needle: &str) -> Report {
        let d = Document::parse(path, text);
        d.report(text, text.find(needle).unwrap())
    }
    #[test]
    fn follows_only_the_base_of_nested_writes_and_keeps_calls_uncertain() {
        for (path, src) in [
            (
                "a.rs",
                "fn f(cart: Cart, k: usize){cart.items[k].cost = 1; cart.tax += 2; cart.save();}",
            ),
            (
                "a.py",
                "def f(cart, k):\n    cart.items[k].cost = 1\n    cart.tax += 2\n    cart.save()",
            ),
            (
                "a.ts",
                "function f(cart: Cart, k: number){cart.items[k].cost = 1; cart.tax++; cart.save();}",
            ),
        ] {
            let r = at(path, src, "cart");
            let writes = r.uses.iter().filter(|s| s.writes_member()).count();
            assert_eq!(writes, 2, "{path}");
            assert_eq!(r.uses[1].label, MEMBER_WRITE);
            assert_eq!(r.uses[2].label, MEMBER_UPDATE);
            assert_eq!(r.uses[3].label, "Method call · mutation unknown");
            let key = at(path, src, "k]");
            assert!(!key.uses.is_empty());
            assert!(!key.uses.iter().any(Site::writes_member));
        }
    }

    #[test]
    fn shadow_and_early_return() {
        let src = "fn f(x:i32){ if x==0 {return;} { let x=42; emit(x); } use_it(x); }";
        let r = at("a.rs", src, "x:i32");
        assert_eq!(r.uses.len(), 3);
        assert_eq!(
            at("a.rs", src, "use_it").guards[0].label,
            "Must be false to continue"
        );
        assert_eq!(at("a.rs", src, "x=42").uses.len(), 2);
    }
    #[test]
    fn guards_across_languages() {
        for (path, src) in [
            (
                "a.py",
                "def login(x):\n    if not x:\n        return\n    save(x)",
            ),
            ("a.js", "function login(x){if (!x) return; save(x);}"),
            (
                "a.ts",
                "function login(x:boolean){if (!x) return; save(x);}",
            ),
        ] {
            let r = at(path, src, "save");
            assert_eq!(r.guards.len(), 1, "{path}");
            assert_eq!(r.effects.iter().filter(|e| e.label == "Return").count(), 1);
        }
    }
    #[test]
    fn atlas() {
        let src = include_str!("../../../gui/src/atlas/mod.rs");
        let r = at("mod.rs", src, "spatial.follow");
        assert_eq!(r.guards.len(), 3);
        assert_eq!(at("mod.rs", src, "self.current = id;").guards.len(), 1);
    }
}
