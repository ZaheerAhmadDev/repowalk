//! Reused tree-sitter parsers and compiled queries.
//!
//! A [`tree_sitter::Parser`] is not shareable across threads, so each thread
//! keeps one parser per grammar and reuses it for every file. A
//! [`tree_sitter::Query`] is immutable after it is built, so each static query
//! is compiled once per process. Creating both per file dominated cold `learn`
//! runs; the grammars themselves are unchanged, so extraction stays the same.

use std::cell::RefCell;
use std::sync::OnceLock;
use tree_sitter::{Language, Parser, Query, Tree};

fn parser_for(lang: Language) -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&lang)
        .expect("bundled tree-sitter grammar");
    parser
}

thread_local! {
    static RUST: RefCell<Parser> = RefCell::new(parser_for(tree_sitter_rust::LANGUAGE.into()));
    static PYTHON: RefCell<Parser> = RefCell::new(parser_for(tree_sitter_python::LANGUAGE.into()));
    static TYPESCRIPT: RefCell<Parser> =
        RefCell::new(parser_for(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()));
    static TSX: RefCell<Parser> =
        RefCell::new(parser_for(tree_sitter_typescript::LANGUAGE_TSX.into()));
    static JAVASCRIPT: RefCell<Parser> =
        RefCell::new(parser_for(tree_sitter_javascript::LANGUAGE.into()));
    static GO: RefCell<Parser> = RefCell::new(parser_for(tree_sitter_go::LANGUAGE.into()));
}

/// Which script grammar a path needs. TSX is not a superset the plain
/// TypeScript grammar can parse, and JavaScript is not TypeScript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptKind {
    TypeScript,
    Tsx,
    JavaScript,
}

pub fn script_kind(file: &str) -> ScriptKind {
    let lower = file.to_ascii_lowercase();
    if lower.ends_with(".tsx") {
        ScriptKind::Tsx
    } else if lower.ends_with(".js")
        || lower.ends_with(".jsx")
        || lower.ends_with(".mjs")
        || lower.ends_with(".cjs")
    {
        ScriptKind::JavaScript
    } else {
        ScriptKind::TypeScript
    }
}

pub fn parse_rust(source: &str) -> Option<Tree> {
    RUST.with(|parser| parser.borrow_mut().parse(source, None))
}

pub fn parse_python(source: &str) -> Option<Tree> {
    PYTHON.with(|parser| parser.borrow_mut().parse(source, None))
}

pub fn parse_go(source: &str) -> Option<Tree> {
    GO.with(|parser| parser.borrow_mut().parse(source, None))
}

pub fn parse_script(kind: ScriptKind, source: &str) -> Option<Tree> {
    match kind {
        ScriptKind::TypeScript => TYPESCRIPT.with(|parser| parser.borrow_mut().parse(source, None)),
        ScriptKind::Tsx => TSX.with(|parser| parser.borrow_mut().parse(source, None)),
        ScriptKind::JavaScript => JAVASCRIPT.with(|parser| parser.borrow_mut().parse(source, None)),
    }
}

/// Compile `source` the first time `slot` is touched, then reuse it.
///
/// A query that fails to compile (it does not, for the queries checked in)
/// yields `None` forever after, which is the same empty extraction the
/// per-file `Query::new(...).ok()` path used.
pub fn query(
    slot: &'static OnceLock<Option<Query>>,
    lang: Language,
    source: &str,
) -> Option<&'static Query> {
    slot.get_or_init(|| Query::new(&lang, source).ok()).as_ref()
}

/// Names used directly by an arithmetic or concatenation expression. Reject
/// the entire expression on a call, access, interpolation or conditional.
pub fn arithmetic_inputs<'s>(expr: tree_sitter::Node<'_>, src: &'s str) -> Option<Vec<&'s str>> {
    let mut stack = vec![expr];
    let mut names = Vec::new();
    while let Some(n) = stack.pop() {
        let text = src.get(n.byte_range())?;
        match n.kind() {
            "identifier" => names.push(text),
            "integer" | "float" | "number" => (),
            "string" if text.starts_with(['\'', '"']) => (),
            "parenthesized_expression" if n.named_child_count() == 1 => {
                stack.push(n.named_child(0)?)
            }
            "binary_operator" | "binary_expression" => {
                let op = src.get(n.child_by_field_name("operator")?.byte_range())?;
                if !matches!(op, "+" | "-" | "*" | "/" | "//" | "%" | "**") {
                    return None;
                }
                stack.push(n.child_by_field_name("right")?);
                stack.push(n.child_by_field_name("left")?);
            }
            _ => return None,
        }
    }
    Some(names)
}

/// A literal key and a single binding at a known key/value API. Keys are
/// used only to join sites in the same file, never included in the UI label.
pub fn storage_call<'s>(
    expr: tree_sitter::Node<'_>,
    src: &'s str,
    python: bool,
) -> Option<(&'s str, &'s str, Option<&'s str>)> {
    let api = src.get(expr.child_by_field_name("function")?.byte_range())?;
    let (store, method) = api.split_once('.')?;
    let write = match (python, store, method) {
        (false, "sessionStorage" | "localStorage", "setItem") | (true, "cache", "set") => true,
        (false, "sessionStorage" | "localStorage", "getItem") | (true, "cache", "get") => false,
        _ => return None,
    };
    let args = expr.child_by_field_name("arguments")?;
    if args.named_child_count() != 1 + usize::from(write) {
        return None;
    }
    let key = args.named_child(0)?;
    if key.kind() != "string" {
        return None;
    }
    let raw = src.get(key.byte_range())?;
    let key = raw.get(1..raw.len().checked_sub(1)?)?;
    if !raw.starts_with(['\'', '"'])
        || key.is_empty()
        || key.len() > 96
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.:".contains(c))
    {
        return None;
    }
    let value = if write {
        let name = args.named_child(1)?;
        if name.kind() != "identifier" {
            return None;
        }
        Some(src.get(name.byte_range())?)
    } else {
        None
    };
    Some((store, key, value))
}
