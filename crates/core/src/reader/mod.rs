//! Source-local evidence. Byte offsets always belong to one exact buffer version.
//! Kept apart from the persisted symbol index, which has only line numbers.
use crate::syntax;
use std::ops::Range;
use tree_sitter::{Node, Tree};

pub mod calls;
mod facts;
pub mod lifecycle;
pub mod paths;
pub mod review;
pub mod slice;
pub mod state;
mod transfers;
pub use facts::{Report, Site};
pub mod rust;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    pub path: String,
    pub version: u64,
    pub range: Range<usize>,
}

/// Stable change detector for local reading positions, never used as authentication.
pub fn version(source: &str) -> u64 {
    source.bytes().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub struct Document {
    pub path: String,
    pub version: u64,
    pub starts: Vec<usize>,
    tree: Option<Tree>,
    pub fields: rust::Fields,
}

pub(super) fn field<'t>(node: Node<'t>, key: &str) -> Option<Node<'t>> {
    node.child_by_field_name(key)
}
pub(super) fn raw<'s>(node: Node, src: &'s str) -> &'s str {
    src.get(node.byte_range()).unwrap_or_default()
}
pub(super) fn children(n: Node) -> impl Iterator<Item = Node> {
    (0..n.named_child_count())
        .filter_map(move |i| n.named_child(i as _))
        .filter(|c| !c.is_extra())
}
pub(super) fn parents(n: Node) -> impl Iterator<Item = Node> {
    std::iter::successors(Some(n), Node::parent)
}

impl Document {
    pub fn parse(path: &str, src: &str) -> Self {
        let tree = match path.rsplit('.').next().unwrap_or_default() {
            "rs" => syntax::parse_rust(src),
            "py" | "pyi" => syntax::parse_python(src),
            "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "mts" | "cts" => {
                syntax::parse_script(syntax::script_kind(path), src)
            }
            "go" => syntax::parse_go(src),
            _ => None,
        };
        let fields = tree
            .as_ref()
            .filter(|_| path.ends_with(".rs"))
            .map(|t| rust::fields(t.root_node(), src))
            .unwrap_or_default();
        Self {
            tree,
            fields,
            ..Self::plain(path, src)
        }
    }
    pub fn plain(path: &str, src: &str) -> Self {
        let starts = std::iter::once(0)
            .chain(src.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Self {
            path: path.into(),
            version: version(src),
            starts,
            tree: None,
            fields: Default::default(),
        }
    }
    pub fn anchor(&self, range: Range<usize>) -> Anchor {
        Anchor {
            path: self.path.clone(),
            version: self.version,
            range,
        }
    }
    pub fn line(&self, byte: usize) -> usize {
        self.starts.partition_point(|&s| s <= byte)
    }
    pub fn row(&self, src: &str, line: usize) -> Range<usize> {
        let start = self
            .starts
            .get(line.saturating_sub(1))
            .copied()
            .unwrap_or(src.len());
        let end = self.starts.get(line).copied().unwrap_or(src.len());
        let len = src
            .get(start..end)
            .unwrap_or_default()
            .trim_end_matches(['\r', '\n'])
            .len();
        start..start + len
    }
    pub fn byte(&self, src: &str, line: usize, column: usize) -> usize {
        let row = self.row(src, line);
        src.get(row.clone())
            .and_then(|s| s.char_indices().nth(column))
            .map_or(row.end, |(b, _)| row.start + b)
    }
    fn node(&self, byte: usize) -> Option<Node<'_>> {
        self.tree
            .as_ref()?
            .root_node()
            .named_descendant_for_byte_range(byte, byte.saturating_add(1))
    }
    /// Innermost named syntax first. The file remains selectable without a grammar.
    pub fn levels(&self, src: &str, byte: usize) -> Vec<Range<usize>> {
        let mut levels: Vec<_> = self
            .node(byte)
            .into_iter()
            .flat_map(parents)
            .map(|n| n.byte_range())
            .collect();
        if src.as_bytes().get(byte).is_none_or(u8::is_ascii_whitespace) {
            let line = self.row(src, self.line(byte));
            levels.retain(|r| r.start <= line.start && r.end >= line.end);
            levels.insert(0, line);
        }
        if levels.is_empty() {
            levels.push(self.row(src, self.line(byte)))
        }
        levels.push(0..src.len());
        levels.dedup();
        levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_line_calls_and_multibyte_offsets() {
        let src = "// π\r\nfn main(){ café(a()); café(b()); }\r\n";
        let d = Document::parse("main.rs", src);
        let b = d.byte(
            src,
            2,
            src[d.starts[1]..src.rfind("café").unwrap()].chars().count(),
        );
        assert_eq!(b, src.rfind("café").unwrap());
        assert_eq!(&src[d.row(src, 1)], "// π");
        let levels = d.levels(src, b);
        assert_eq!(&src[levels[0].clone()], "café");
        assert_eq!(&src[levels[1].clone()], "café(b())");
        assert_ne!(d.version, version(&src.replace("b()", "c()")));
    }
}
