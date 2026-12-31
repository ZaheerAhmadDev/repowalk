//! A call is anchored by its exact expression and argument ranges. A spelling
//! hit is a candidate only. Always inspect the receiver before choosing a jump.
use super::*;
use crate::model::{Index, Symbol, SymbolKind};

#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub receiver: Option<String>,
    pub owner: Option<String>,
    pub lexical_target: Option<(String, usize)>,
    pub span: Range<usize>,
    pub args: Vec<Range<usize>>,
    pub positional: bool,
    pub indirect: bool,
}
#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub span: Range<usize>,
}

pub(super) fn function(n: Node) -> bool {
    matches!(
        n.kind(),
        "function_item"
            | "function_definition"
            | "function_declaration"
            | "method_definition"
            | "arrow_function"
            | "function_expression"
            | "method_declaration"
            | "closure_expression"
    )
}

// Prefer a single direct sibling declaration for self/this. Do not
// specialize arbitrary typed parameters, overload sets or inherited methods.
fn sibling(call: Node, src: &str, receiver: &str, method: &str) -> Option<(String, usize)> {
    let current = parents(call).find(|p| function(*p))?;
    let body = current.parent()?;
    let class = body.parent()?;
    let python = match (receiver, current.kind(), class.kind()) {
        ("self", "function_definition", "class_definition") => true,
        ("this", "method_definition", "class_declaration") => false,
        _ => return None,
    };
    if class.has_error()
        || field(class, "superclasses").is_some()
        || children(class)
            .any(|n| n.kind() == "class_heritage" && !raw(n, src).starts_with("implements "))
    {
        return None;
    }
    let mut methods =
        children(body).filter(|m| field(*m, "name").is_some_and(|key| raw(key, src) == method));
    let target = methods.next().filter(|_| methods.next().is_none())?;
    if target.kind() != current.kind() {
        return None;
    }
    if python {
        for f in [current, target] {
            if raw(field(f, "parameters")?.named_child(0)?, src) != "self" {
                return None;
            }
        }
        let nodes = super::facts::visit(current, 16000);
        if nodes.len() == 16000
            || nodes
                .iter()
                .any(|n| field(*n, "left").is_some_and(|l| raw(l, src) == "self"))
        {
            return None;
        }
    }
    Some((
        raw(field(class, "name")?, src).into(),
        target.start_position().row + 1,
    ))
}

impl Document {
    pub fn call(&self, src: &str, byte: usize) -> Option<Call> {
        let call = parents(self.node(byte)?)
            .take_while(|n| !function(*n))
            .find(|n| matches!(n.kind(), "call_expression" | "call"))?;
        let func = field(call, "function")?;
        let args = field(call, "arguments")?;
        let name = field(func, "field")
            .or_else(|| field(func, "property"))
            .or_else(|| field(func, "attribute"))
            .or_else(|| field(func, "name"))
            .unwrap_or(func);
        let receiver = field(func, "value")
            .or_else(|| field(func, "object"))
            .or_else(|| field(func, "path"))
            .map(|n| raw(n, src).to_string());
        let lexical = receiver
            .as_deref()
            .and_then(|r| sibling(call, src, r, raw(name, src)));
        let lexical_target = lexical.as_ref().map(|(_, line)| (self.path.clone(), *line));
        let owner = lexical
            .map(|(class, _)| class)
            .or_else(|| rust::receiver(call, src, &self.fields));
        // A parameter or local binding called like a function can mask a
        // same-named global. Stop even if the global has matching arity.
        let indirect = func.kind() == "identifier"
            && parents(call).find(|n| function(*n)).is_some_and(|scope| {
                let nodes = super::facts::visit(scope, 16000);
                nodes.len() == 16000
                    || nodes
                        .into_iter()
                        .take_while(|n| n.start_byte() < func.start_byte())
                        .any(|n| {
                            n.kind() == "identifier"
                                && raw(n, src) == raw(func, src)
                                && (super::facts::declaration(n).is_some()
                                    || n.parent().is_some_and(|p| {
                                        p.kind() == "assignment" && field(p, "left") == Some(n)
                                    }))
                        })
            });
        let positional = !indirect
            && !call.has_error()
            && !children(args).any(|n| {
                matches!(
                    n.kind(),
                    "spread_element" | "list_splat" | "dictionary_splat" | "keyword_argument"
                )
            });
        Some(Call {
            name: raw(name, src).into(),
            receiver,
            owner,
            lexical_target,
            span: call.byte_range(),
            args: children(args).map(|n| n.byte_range()).collect(),
            positional,
            indirect,
        })
    }
    /// Match only a call that is the entire initializer of a single local name.
    pub fn result_binding(&self, src: &str, call: &Call) -> Option<Range<usize>> {
        if self.version != version(src) {
            return None;
        }
        let node = parents(self.node(call.span.start)?).find(|n| {
            matches!(n.kind(), "call" | "call_expression") && n.byte_range() == call.span
        })?;
        let binding = node.parent()?;
        if binding.has_error() || !parents(binding).any(function) {
            return None;
        }
        let (left, right) = match binding.kind() {
            "let_declaration" => ("pattern", "value"),
            "variable_declarator" => ("name", "value"),
            "assignment" if binding.parent()?.kind() == "expression_statement" => ("left", "right"),
            _ => return None,
        };
        let target = field(binding, left)?;
        if field(binding, right)? != node || target.kind() != "identifier" {
            return None;
        }
        let span = target.byte_range();
        (raw(target, src) != "_" && self.is_local_name(span.clone())).then_some(span)
    }

    /// A single explicit terminal return, or a Rust block's final identifier.
    pub fn returned_name(&self, src: &str, line: usize, name: &str) -> Option<Range<usize>> {
        if version(src) != self.version {
            return None;
        }
        let row = self.row(src, line);
        let mut defs = src
            .get(row.clone())?
            .match_indices(name)
            .filter_map(|(i, _)| {
                let n = self.node(row.start + i)?;
                parents(n)
                    .find(|f| function(*f) && field(*f, "name") == Some(n) && raw(n, src) == name)
            });
        let fun = defs.next()?;
        if defs.next().is_some() || fun.has_error() {
            return None;
        }
        let body = field(fun, "body")?;
        let last = children(body).last()?;
        let tail = if last.kind() == "expression_statement" {
            children(last).next()?
        } else {
            last
        };
        let mut stack = vec![body];
        while let Some(n) = stack.pop() {
            if function(n) {
                continue;
            }
            if matches!(n.kind(), "return_statement" | "return_expression") && n != tail {
                return None;
            }
            stack.extend(children(n));
        }
        let value = match tail.kind() {
            "return_statement" | "return_expression" => {
                let mut values = children(tail);
                let value = values.next()?;
                if values.next().is_some() {
                    return None;
                }
                value
            }
            "identifier" if fun.kind() == "function_item" && tail == last => tail,
            _ => return None,
        };
        (value.kind() == "identifier" && self.is_local_name(value.byte_range()))
            .then(|| value.byte_range())
    }

    pub fn parameters(&self, src: &str, line: usize, name: &str) -> Option<Vec<Parameter>> {
        let row = self.row(src, line);
        for (offset, _) in src.get(row.clone())?.match_indices(name) {
            let n = self.node(row.start + offset)?;
            if raw(n, src) != name {
                continue;
            }
            let Some(fun) = parents(n).find(|f| function(*f) && field(*f, "name") == Some(n))
            else {
                continue;
            };
            let params = field(fun, "parameters")?;
            if params.has_error() {
                return None;
            }
            let mut result = Vec::new();
            for param in children(params) {
                if param.kind() == "self_parameter" {
                    continue;
                }
                if matches!(
                    param.kind(),
                    "list_splat_pattern" | "dictionary_splat_pattern" | "rest_pattern"
                ) {
                    return None;
                }
                let ident = field(param, "pattern")
                    .or_else(|| field(param, "name"))
                    .or_else(|| children(param).next())
                    .unwrap_or(param);
                if ident.kind() != "identifier" {
                    return None;
                }
                result.push(Parameter {
                    name: raw(ident, src).into(),
                    span: ident.byte_range(),
                });
            }
            return Some(result);
        }
        None
    }
}
impl Call {
    pub fn candidates<'a>(&self, idx: &'a Index) -> Vec<&'a Symbol> {
        if self.indirect {
            return vec![];
        }
        idx.symbols
            .iter()
            .filter(|s| {
                matches!(s.kind, SymbolKind::Method | SymbolKind::Function)
                    && s.name == self.name
                    && match &self.lexical_target {
                        Some((path, line)) => s.file == *path && s.start_line == *line,
                        None => self
                            .owner
                            .as_ref()
                            .is_none_or(|owner| s.container.as_ref() == Some(owner)),
                    }
            })
            .collect()
    }
    pub fn paired<'a>(&self, params: &'a [Parameter], byte: usize) -> Option<&'a Parameter> {
        if !self.positional
            || params.len() != self.args.len()
            || self.receiver.is_some() && self.owner.is_none()
        {
            return None;
        }
        params.get(self.args.iter().position(|r| r.contains(&byte))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sibling_resolution_rejects_unions_overloads_and_decorated_methods() {
        for (path,src,expected) in [
            ("a.py","class A:\n    def send(self,x): return x\n    def run(self,x): return self.send(x)",Some("A")),
            ("a.ts","class A implements Sender {send(x:number){return x} run(x:number){return this.send(x)}}",Some("A")),
            ("a.ts","class A {send(x:number):number; send(x:string):string; send(x:any){return x} run(){this.send(2)}}",None),
            ("a.ts","function run(v:A|B){v.send(2)}",None),
            ("a.py","class A:\n    @staticmethod\n    def send(x): return x\n    def run(self,x): return self.send(x)",None)
        ]{
            let doc=Document::parse(path,src);
            let call=doc.call(src,src.rfind("send").unwrap()).unwrap();
            assert_eq!(call.owner.as_deref(),expected,"{src}");
            assert_eq!(call.lexical_target.is_some(),expected.is_some());
        }
    }
    #[test]
    fn direct_results_need_one_untransformed_local_binding() {
        for (path, source) in [
            ("a.rs", "fn f() { let bill = price(x); send(bill); }"),
            (
                "a.js",
                "function f() { const bill = price(x); send(bill); }",
            ),
            ("a.py", "def f():\n    bill = price(x)\n    send(bill)"),
        ] {
            let doc = Document::parse(path, source);
            let call = doc.call(source, source.find("price").unwrap()).unwrap();
            let range = doc.result_binding(source, &call).unwrap();
            assert_eq!(&source[range], "bill");
            assert!(doc.result_binding("", &call).is_none());
        }
        for expr in [
            "let bill = price(x) + 1;",
            "let bill = wrap(price(x));",
            "let (a, b) = price(x);",
            "let _ = price(x);",
            "price(x);",
        ] {
            let source = format!("fn f() {{ {expr} }}");
            let doc = Document::parse("a.rs", &source);
            let call = doc.call(&source, source.find("price").unwrap()).unwrap();
            assert!(doc.result_binding(&source, &call).is_none(), "{expr}");
        }
    }

    #[test]
    fn return_requires_one_direct_terminal_name() {
        for (file, src) in [
            ("f.py", "def f(x):\n    return x"),
            ("f.js", "function f(x) { return x; }"),
            ("f.rs", "fn f(x: i32) -> i32 { x }"),
        ] {
            let d = Document::parse(file, src);
            let span = d.returned_name(src, 1, "f").unwrap();
            assert_eq!(span.start, src.rfind('x').unwrap());
            assert!(d.returned_name("", 1, "f").is_none());
        }
        for src in [
            "function f(x) { if (x) return y; return x; }",
            "function f(x) { return x + 1; }",
            "function f(x) { x; }",
        ] {
            let d = Document::parse("f.js", src);
            assert!(d.returned_name(src, 1, "f").is_none());
        }
    }

    #[test]
    fn receiver_and_argument_mapping() {
        let a="struct Atlas { spatial: spatial::Map }\nimpl Atlas { fn go(&self,id:usize){ self.spatial.follow(\n*old, id, view); } }";
        let b="impl Map {\nfn follow(&self, from:usize,to:usize,view:&View) {self.link(from,to,true,ev);}\nfn link(&self,id:usize,next:usize,inc:bool,ev:Ev){} }";
        let d = Document::parse("a.rs", a);
        let other = Document::parse("b.rs", b);
        let byte = a.rfind("id").unwrap();
        let c = d.call(a, byte).unwrap();
        assert_eq!(c.owner.as_deref(), Some("Map"));
        let params = other.parameters(b, 2, "follow").unwrap();
        assert_eq!(c.paired(&params, byte).unwrap().name, "to");
        assert!(c.paired(&params[..1], byte).is_none());
        let link = b.find(",to,true").unwrap() + 1;
        let dest = other.call(b, link).unwrap();
        assert_eq!(
            dest.paired(&other.parameters(b, 3, "link").unwrap(), link)
                .unwrap()
                .name,
            "next"
        );
    }
    #[test]
    fn reject_stale_name_prefixes_and_rest_parameters() {
        let renamed = "def payment(amount): return amount";
        let d = Document::parse("shop.py", renamed);
        assert!(d.parameters(renamed, 1, "pay").is_none());
        let rest = "def pay(*amounts): return amounts";
        let d = Document::parse("shop.py", rest);
        assert!(d.parameters(rest, 1, "pay").is_none());
    }

    #[test]
    fn no_invented_dynamic_mapping() {
        let dynamic = "def pay(send,amount):\n    send(amount)";
        let d = Document::parse("pay.py", dynamic);
        assert!(
            d.call(dynamic, dynamic.rfind("send").unwrap())
                .unwrap()
                .indirect
        );
        let a = "const π = obj.run(x, ...rest);";
        let d = Document::parse("a.ts", a);
        let call = d.call(a, a.find("run").unwrap()).unwrap();
        assert_eq!(call.name, "run");
        assert!(!call.positional);
        assert_eq!(call.owner, None);
    }
}
