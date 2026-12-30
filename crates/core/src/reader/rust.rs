//! Resolve direct self.field.method calls using a unique declared struct field.
//! No guesses through generic wrappers or arbitrary expression chains.
use super::{children, field, parents, raw};
use std::collections::BTreeMap;
use tree_sitter::Node;

pub type Fields = BTreeMap<(String, String), Option<String>>;

pub fn fields(root: Node, src: &str) -> Fields {
    let mut out = Fields::new();
    for item in children(root).filter(|n| n.kind() == "struct_item") {
        let (Some(owner), Some(body)) = (field(item, "name"), field(item, "body")) else {
            continue;
        };
        for decl in children(body) {
            let (Some(key), Some(ty)) = (field(decl, "name"), field(decl, "type")) else {
                continue;
            };
            let name = match ty.kind() {
                "type_identifier" => Some(ty),
                "scoped_type_identifier" => field(ty, "name"),
                _ => None,
            };
            out.entry((raw(owner, src).into(), raw(key, src).into()))
                .and_modify(|v| *v = None)
                .or_insert_with(|| name.map(|n| raw(n, src).into()));
        }
    }
    out
}
pub fn receiver(call: Node, src: &str, fields: &Fields) -> Option<String> {
    let method = field(call, "function")?;
    let recv = field(method, "value")?;
    let owner = parents(call).find(|n| n.kind() == "impl_item")?;
    let mut ty = field(owner, "type")?;
    if ty.kind() == "generic_type" {
        ty = field(ty, "type")?;
    }
    if ty.kind() != "type_identifier" {
        return None;
    }
    let name = raw(ty, src);
    if recv.kind() == "self" {
        return Some(name.into());
    }
    if field(recv, "value")?.kind() != "self" {
        return None;
    }
    let key = raw(field(recv, "field")?, src);
    fields.get(&(name.to_string(), key.to_string()))?.clone()
}

#[cfg(test)]
mod tests {
    use crate::{model::*, parse_rust, resolve};
    #[test]
    fn field_method_beats_same_file_name() {
        let mut idx = Index::new(".");
        for (path,src) in [("src/mod.rs","struct Atlas { spatial: spatial::Map }\nimpl Atlas {\nfn follow(&self, n:usize) {}\nfn go(&self){self.spatial.follow(1,2,3);} }"),("src/spatial.rs","impl Map {\nfn follow(&self,a:u8,b:u8,c:u8){} }")]{
 let (defs,calls,_)=parse_rust::extract(src,path);
 idx.files.push(FileEntry{path:path.into(),lang:"Rust".into(),lines:4,mtime:0,is_entrypoint:false});
 idx.symbols.extend(defs);idx.call_sites.extend(calls);
 }
        let edges = resolve::resolve(&idx.files, &idx.symbols, &idx.call_sites);
        assert_eq!(edges[0].callee, "src/spatial.rs:2");
        assert_eq!(edges[0].confidence, Confidence::Exact);
    }
}
