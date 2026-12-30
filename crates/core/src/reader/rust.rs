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

/// Incremental analysis must rebind unchanged callers when definitions move.
/// The private stamp file owns the receiver evidence, independent of Index.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Hint {
    pub line: usize,
    pub column: usize,
    pub owner: String,
    pub method: String,
    pub args: usize,
}

pub(crate) fn rebind(
    idx: &crate::model::Index,
    analysis: &mut crate::analysis::Analysis,
    hints: &BTreeMap<String, Vec<Hint>>,
) {
    use crate::model::{Symbol, SymbolKind};
    let mut methods: BTreeMap<(&str, &str), Vec<&Symbol>> = BTreeMap::new();
    for s in idx
        .symbols
        .iter()
        .filter(|s| s.kind == SymbolKind::Method && s.file.ends_with(".rs"))
    {
        if let Some(owner) = &s.container {
            methods.entry((owner, &s.name)).or_default().push(s)
        }
    }
    let mut arities = BTreeMap::new();
    for usage in analysis
        .uses
        .iter_mut()
        .filter(|u| u.kind == crate::analysis::UseKind::Call)
    {
        let Some(file) = hints.get(&usage.file) else {
            continue;
        };
        let Ok(i) = file.binary_search_by_key(&(usage.line, usage.col), |h| (h.line, h.column))
        else {
            continue;
        };
        let h = &file[i];
        let mut matches = methods
            .get(&(h.owner.as_str(), h.method.as_str()))
            .into_iter()
            .flatten()
            .filter(|s| {
                let arity = arities.entry(s.signature.as_str()).or_insert_with(|| {
                    let text = format!("{} {{}}", s.signature.trim_end_matches(';'));
                    let tree = crate::syntax::parse_rust(&text)?;
                    let root = tree.root_node();
                    let f = root.named_child(0)?;
                    let params = field(f, "parameters")?;
                    if params.has_error() || !children(params).any(|n| n.kind() == "self_parameter")
                    {
                        return None;
                    }
                    Some(children(params).filter(|n| n.kind() == "parameter").count())
                });
                *arity == Some(h.args)
            });
        usage.target = match (matches.next(), matches.next()) {
            (Some(s), None) => s.id.clone(),
            _ => h.method.clone(),
        };
    }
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
