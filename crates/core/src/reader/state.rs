//! Direct writes to a selected self/this field in one class or impl block.
use super::{calls::function, children, facts, field, parents, raw, Document, Node, Site};

#[derive(Debug)]
pub struct Write {
    pub method: String,
    pub site: Site,
    pub guards: Vec<Site>,
}
#[derive(Debug)]
pub struct State {
    pub name: String,
    pub writes: Vec<Write>,
    pub partial: bool,
}

fn member<'a>(n: Node<'a>, src: &str) -> Option<Node<'a>> {
    let (receiver, key) = match n.kind() {
        "attribute" => ("object", "attribute"),
        "field_expression" => ("value", "field"),
        "member_expression" => ("object", "property"),
        _ => return None,
    };
    let recv = field(n, receiver)?;
    if !matches!(raw(recv, src), "self" | "this") {
        return None;
    }
    field(n, key)
}
fn owner(n: Node) -> bool {
    matches!(
        n.kind(),
        "class_definition" | "class_declaration" | "impl_item" | "class"
    )
}
impl Document {
    pub fn field_name<'s>(&self, src: &'s str, byte: usize) -> Option<&'s str> {
        let node = self.node(byte)?;
        let key = parents(node)
            .take_while(|p| !function(*p))
            .find_map(|p| member(p, src))?;
        parents(key).find(|p| owner(*p))?;
        Some(raw(key, src))
    }
    pub fn field_state(&self, src: &str, byte: usize) -> Option<State> {
        let name = self.field_name(src, byte)?;
        let body = field(parents(self.node(byte)?).find(|p| owner(*p))?, "body")?;
        let mut state = State {
            name: name.into(),
            writes: vec![],
            partial: false,
        };
        let mut budget = 16_000;
        for decl in children(body) {
            let method = field(decl, "definition").unwrap_or(decl);
            if !function(method) {
                continue;
            }
            let Some(label) = field(method, "name") else {
                continue;
            };
            let nodes = facts::visit(method, budget);
            state.partial |= nodes.len() == budget;
            budget -= nodes.len();
            for access in nodes {
                let Some(property) = member(access, src) else {
                    continue;
                };
                if raw(property, src) != name {
                    continue;
                }
                let Some(parent) = access.parent() else {
                    continue;
                };
                let label_kind = match parent.kind() {
                    "assignment" | "assignment_expression"
                        if field(parent, "left") == Some(access) =>
                    {
                        "Set field"
                    }
                    "augmented_assignment"
                    | "compound_assignment_expr"
                    | "augmented_assignment_expression"
                        if field(parent, "left") == Some(access) =>
                    {
                        "Update field"
                    }
                    "update_expression" => "Update field",
                    _ => continue,
                };
                if state.writes.len() >= 100 {
                    state.partial = true;
                    return Some(state);
                }
                state.writes.push(Write {
                    method: raw(label, src).into(),
                    site: Site {
                        range: property.byte_range(),
                        label: label_kind,
                    },
                    guards: facts::guards(access),
                });
            }
            if budget == 0 {
                break;
            }
        }
        Some(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_tracks_guarded_writes_across_only_the_selected_owner() {
        for (path,src) in [
            ("a.py","class A:\n    def set(self):\n        self.x = 0\n    def tick(self):\n        if ok:\n            self.x += 1\nclass B:\n    def tick(self):\n        self.x = 3"),
            ("a.ts","class A { set(){this.x=0} tick(){if(ok){this.x++} other.x=1;} } class B{tick(){this.x=3}}"),
            ("a.rs","impl A {fn set(&mut self){self.x=0;} fn tick(&mut self){if ok {self.x+=1;}}} impl B{fn tick(&mut self){self.x=3;}}")
        ]{
            let d=Document::parse(path,src);
            let state=d.field_state(src,src.find(".x").unwrap()+1).unwrap();
            assert_eq!(state.writes.len(),2,"{path} {state:?}");
            assert_eq!(state.writes[1].method,"tick");
            assert_eq!(state.writes[1].guards.len(),1);
        }
    }
}
