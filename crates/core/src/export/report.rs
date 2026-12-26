//! Markdown architecture report. OWNER: PROD-2.
//!
//! Pure and deterministic: no I/O, no clock, no absolute paths (the repo root is
//! reduced to its final path component). Complexity uses the shared aggregates.
use super::{mermaid, Diagram};
use crate::analysis::{Analysis, FunctionCfg};
use crate::complexity;
use crate::metrics;
use crate::model::{EdgeKind, Index, Symbol, SymbolKind};
use std::collections::{BTreeMap, BTreeSet};

const HOTSPOT_LIMIT: usize = 20;
const USES_LIMIT: usize = 10;

/// Build the self-contained Markdown report.
pub fn markdown(index: &Index, analysis: &Analysis, head: Option<&str>) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# repowalk architecture report — {}\n\n",
        repo_name(&index.repo_root)
    ));

    out.push_str("[Overview](#overview) · [Source guide](#source-guide) · [Modules](#module-map) · [Complexity](#complexity) · [Diagrams](#diagrams)\n\n");
    if let Some(id) = head {
        out.push_str(&format!(
            "Local HEAD at export `{id}`. The index may include uncommitted changes.\n\n"
        ));
    } else {
        out.push_str("Revision unavailable. This report describes the local index.\n\n");
    }
    overview(&mut out, index, analysis);
    source_guide(&mut out, index);
    module_map(&mut out, analysis);
    module_coupling(&mut out, analysis);
    complexity_section(&mut out, analysis);
    unused_variables(&mut out, analysis);
    type_inventory(&mut out, analysis);
    top_references(&mut out, index, analysis);
    diagrams(&mut out, index, analysis);

    out
}

/// Final path component of the repo root, so no absolute path leaks into a diff.
fn repo_name(root: &str) -> String {
    root.rsplit(['/', '\\'])
        .find(|s| !s.is_empty())
        .unwrap_or("repository")
        .to_string()
}

fn overview(out: &mut String, index: &Index, analysis: &Analysis) {
    let m = metrics::compute(index);
    let calls = index
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Call)
        .count();
    let langs = if m.langs.is_empty() {
        "none".to_string()
    } else {
        m.langs
            .iter()
            .map(|(lang, n)| format!("{lang} ({n} file{})", if *n == 1 { "" } else { "s" }))
            .collect::<Vec<_>>()
            .join(", ")
    };

    out.push_str("## Overview\n\n");
    out.push_str("| metric | value |\n|---|---|\n");
    out.push_str(&format!("| files | {} |\n", index.files.len()));
    out.push_str(&format!("| lines of code | {} |\n", m.total_loc));
    out.push_str(&format!("| symbols | {} |\n", index.symbols.len()));
    out.push_str(&format!("| call edges | {calls} |\n"));
    out.push_str(&format!("| modules | {} |\n", analysis.modules.len()));
    out.push_str(&format!("| types | {} |\n", analysis.types.len()));
    out.push_str(&format!("| variables | {} |\n", analysis.variables.len()));
    out.push_str(&format!("| language mix | {langs} |\n"));
    out.push('\n');
}

fn module_map(out: &mut String, analysis: &Analysis) {
    out.push_str("## Module map\n\n");
    if analysis.modules.is_empty() {
        out.push_str("_Module graph unavailable (analyzer pending)._\n\n");
        return;
    }

    let mut modules = analysis.modules.clone();
    modules.sort_by(|a, b| a.id.cmp(&b.id));
    out.push_str("| module | kind | loc | symbols |\n|---|---|---|---|\n");
    for m in &modules {
        out.push_str(&format!(
            "| `{}` | {:?} | {} | {} |\n",
            m.id, m.kind, m.loc, m.symbols
        ));
    }
    out.push('\n');

    let mut edges = analysis.module_edges.clone();
    edges.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.from.cmp(&b.from)));
    if !edges.is_empty() {
        out.push_str("Top import edges:\n\n");
        for e in edges.iter().take(USES_LIMIT) {
            out.push_str(&format!(
                "- `{}` → `{}` ({}, count {})\n",
                e.from,
                e.to,
                format!("{:?}", e.kind).to_lowercase(),
                e.count
            ));
        }
        out.push('\n');
    }
}

/// Martin instability over import edges. Submodule edges are not coupling.
fn module_coupling(out: &mut String, analysis: &Analysis) {
    out.push_str("## Module coupling\n\n");
    let rows = crate::modules::coupling(&analysis.module_edges);
    if rows.is_empty() {
        out.push_str("_No import edges to score._\n\n");
        return;
    }
    out.push_str(
        "Instability is `I = Ce / (Ca + Ce)` over import edges. \
         Ca is how many modules import this one; Ce is how many it imports. \
         Submodule edges are containment and are not counted.\n\n",
    );
    out.push_str("| module | Ca | Ce | I |\n|---|---|---|---|\n");
    for row in rows.iter().take(USES_LIMIT) {
        out.push_str(&format!(
            "| `{}` | {} | {} | {} |\n",
            row.id,
            row.ca,
            row.ce,
            row.instability_label()
        ));
    }
    out.push('\n');
}

// Always relative, even when a path starts with a URL-like prefix. Percent
// encode Markdown delimiters and refuse absolute or parent-traversing input.
fn source_link(path: &str, line: usize) -> String {
    if path.starts_with('/')
        || path.split('/').any(|p| p == ".." || p.is_empty())
        || path.contains('\\')
    {
        return "Unavailable".into();
    }
    let mut href = String::from("./");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"._-/".contains(&byte) {
            href.push(char::from(byte));
        } else {
            href.push_str(&format!("%{byte:02X}"));
        }
    }
    let mut label = String::new();
    for ch in path.escape_debug().to_string().chars() {
        if "[]\\`*_|<>".contains(ch) {
            label.push('\\');
        }
        label.push(ch);
    }
    if line > 0 {
        href.push_str(&format!("#L{line}"));
        label.push_str(&format!(":{line}"));
    }
    format!("[{label}]({href})")
}

fn source_guide(out: &mut String, index: &Index) {
    use crate::model::Confidence;
    out.push_str("## Source guide\n\nSave this report in the repository root for relative source links. Line numbers refer to the indexed files.\n\n");
    let mut counts = [0usize; 4];
    for e in &index.edges {
        counts[match e.confidence {
            Confidence::Exact => 0,
            Confidence::NameOnly => 1,
            Confidence::Ambiguous => 2,
            Confidence::Unresolved => 3,
        }] += 1;
    }
    let [exact, named, ambiguous, missing] = counts;
    out.push_str(&format!("Static links include {exact} exact, {named} by name, {ambiguous} ambiguous and {missing} unresolved. Names can refer to unrelated code. Execution remains unknown.\n\n"));
    let mut first = BTreeMap::new();
    for s in &index.symbols {
        first
            .entry(&s.file)
            .and_modify(|line: &mut usize| *line = (*line).min(s.start_line))
            .or_insert(s.start_line);
    }
    let tour = crate::tour::tour(index, 12);
    if tour.is_empty() {
        out.push_str("No recommended reading order available.\n\n");
    } else {
        out.push_str("### Suggested reading order\n\n");
        for (i, stop) in tour.iter().enumerate() {
            let line = first.get(&stop.path).copied().unwrap_or(0);
            out.push_str(&format!("{}. {}\n", i + 1, source_link(&stop.path, line)));
        }
        out.push('\n');
    }
}

fn complexity_section(out: &mut String, analysis: &Analysis) {
    out.push_str("## Complexity\n\n");

    if analysis.cfgs.is_empty() {
        out.push_str("_No control-flow data available._\n\n");
        return;
    }

    out.push_str("### Hotspots\n\n");
    out.push_str(
        "| symbol | file | line | cyclomatic | nesting | cognitive |\n|---|---|---|---|---|---|\n",
    );
    for h in complexity::hotspots(analysis, HOTSPOT_LIMIT) {
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} |\n",
            h.symbol,
            source_link(&h.file, h.line),
            h.line,
            h.cyclomatic,
            h.max_nesting,
            h.cognitive
        ));
    }
    out.push('\n');

    out.push_str("### Per file\n\n");
    out.push_str("| file | total | max | functions |\n|---|---|---|---|\n");
    for f in complexity::per_file(analysis) {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            source_link(&f.file, 0),
            f.total,
            f.max,
            f.functions
        ));
    }
    out.push('\n');
}

fn unused_variables(out: &mut String, analysis: &Analysis) {
    let count = metrics::unused_variable_count(analysis);
    out.push_str("## Unused variables\n\n");
    out.push_str(&format!(
        "{count} variable{} with `reads == 0` (dead-code candidates).\n\n",
        if count == 1 { "" } else { "s" }
    ));
}

fn type_inventory(out: &mut String, analysis: &Analysis) {
    out.push_str("## Types\n\n");
    if analysis.types.is_empty() {
        out.push_str("_No type declarations available._\n\n");
        return;
    }
    let mut types = analysis.types.clone();
    types.sort_by(|a, b| a.file.cmp(&b.file).then_with(|| a.name.cmp(&b.name)));
    out.push_str("| type | kind | file | line | fields | methods |\n|---|---|---|---|---|---|\n");
    for t in &types {
        let methods = t.methods.iter().collect::<BTreeSet<_>>().len();
        out.push_str(&format!(
            "| `{}` | {:?} | `{}` | {} | {} | {} |\n",
            t.name,
            t.kind,
            t.file,
            t.line,
            t.fields.len(),
            methods
        ));
    }
    out.push('\n');
}

fn top_references(out: &mut String, index: &Index, analysis: &Analysis) {
    out.push_str("## Top referenced symbols\n\n");
    if analysis.uses.is_empty() {
        out.push_str("_No reference data available._\n\n");
        return;
    }

    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for u in &analysis.uses {
        *counts.entry(u.target.as_str()).or_default() += 1;
    }
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    out.push_str("| symbol | uses |\n|---|---|\n");
    for (target, n) in ranked.iter().take(USES_LIMIT) {
        out.push_str(&format!(
            "| `{}` | {} |\n",
            super::util::symbol_name(index, target),
            n
        ));
    }
    out.push('\n');
}

fn pick_cfg_symbol(index: &Index, analysis: &Analysis) -> String {
    if let Some(h) = complexity::hotspots(analysis, 1).into_iter().next() {
        if !h.symbol.is_empty() {
            return h.symbol;
        }
    }
    let mut cfgs: Vec<&FunctionCfg> = analysis.cfgs.iter().collect();
    cfgs.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    if let Some(c) = cfgs.first() {
        return c.symbol.clone();
    }
    let mut syms: Vec<&Symbol> = index
        .symbols
        .iter()
        .filter(|s| matches!(s.kind, SymbolKind::Function | SymbolKind::Method))
        .collect();
    syms.sort_by(|a, b| a.id.cmp(&b.id));
    syms.first().map(|s| s.id.clone()).unwrap_or_default()
}

fn diagrams(out: &mut String, index: &Index, analysis: &Analysis) {
    out.push_str("## Diagrams\n\n");

    out.push_str("### Call graph\n\n```mermaid\n");
    out.push_str(&mermaid(index, analysis, &Diagram::CallGraph));
    out.push_str("```\n\n");

    let cfg_symbol = pick_cfg_symbol(index, analysis);
    out.push_str(&format!(
        "### Control-flow graph — `{}`\n\n```mermaid\n",
        if cfg_symbol.is_empty() {
            "(none)".to_string()
        } else {
            cfg_symbol.clone()
        }
    ));
    out.push_str(&mermaid(
        index,
        analysis,
        &Diagram::Cfg { symbol: cfg_symbol },
    ));
    out.push_str("```\n\n");

    out.push_str("### Types\n\n```mermaid\n");
    out.push_str(&mermaid(index, analysis, &Diagram::Types));
    out.push_str("```\n\n");

    out.push_str("### Modules\n\n```mermaid\n");
    out.push_str(&mermaid(index, analysis, &Diagram::Modules));
    out.push_str("```\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_are_safe_relative_links() {
        assert!(source_link("src/a #](x).py", 8).ends_with("(./src/a%20%23%5D%28x%29.py#L8)"));
        assert_eq!(source_link("../other", 8), "Unavailable");
        assert_eq!(source_link("/other", 1), "Unavailable");
        assert!(source_link("file:other.rs", 0).ends_with("(./file%3Aother.rs)"));
    }
    #[test]
    fn report_labels_confidence_and_checkout_scope() {
        let md = markdown(&Index::new("."), &Analysis::new(), Some("123abc"));
        assert!(md.contains("HEAD at export `123abc`"));
        assert!(md.contains("0 ambiguous and 0 unresolved"));
        assert!(md.contains("[Source guide](#source-guide)"));
    }
}
