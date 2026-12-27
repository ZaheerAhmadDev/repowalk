//! Diagram & report emitters (F8) — shared by the GUI export menu and the CLI.
//!
//! OWNER: PROD-2 (card PROD-2). **Pure functions**: data in, text out. No file
//! I/O, no filesystem, no network — the caller decides where bytes land. That is
//! what lets `repowalk graph --format dot` (PROD-3) reuse exactly what the GUI
//! Export menu renders, instead of a second implementation drifting.
pub mod directory;
pub mod dot;
pub mod mermaid;
pub mod raster;
pub mod report;
pub mod svg;

/// Internal, backend-neutral graph model + helpers shared by the emitters.
/// Private: the public surface of this module stays the four `render` fns.
mod util;

use crate::analysis::Analysis;
use crate::model::Index;

/// Which diagram to render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagram {
    /// Call graph over the index (structural `Call` edges).
    CallGraph,
    /// Control-flow graph of one function, given its symbol id (`file:line`).
    Cfg { symbol: String },
    /// Type / class diagram (structs, enums, traits, classes, interfaces).
    Types,
    /// Crate / directory / module structure with import edges.
    Modules,
    /// Directory tree of the actually indexed files: real directory and file
    /// names only (nothing invented). The flag turns on optional dashed
    /// aggregated `Import` edges between directories; callers that do not ask
    /// get the plain containment tree (`imports: false` default).
    Directory { imports: bool },
}

/// Mermaid diagram **body** (no ``` fence — the caller adds one).
pub fn mermaid(index: &Index, analysis: &Analysis, diagram: &Diagram) -> String {
    mermaid::render(index, analysis, diagram)
}

/// Graphviz DOT source.
pub fn dot(index: &Index, analysis: &Analysis, diagram: &Diagram) -> String {
    dot::render(index, analysis, diagram)
}

/// Standalone SVG (hand-rolled; no SVG crate).
pub fn svg(index: &Index, analysis: &Analysis, diagram: &Diagram) -> String {
    svg::render(index, analysis, diagram)
}

/// PNG of the same diagram (hand-rolled; no image crate).
pub fn png(index: &Index, analysis: &Analysis, diagram: &Diagram) -> Vec<u8> {
    raster::png(index, analysis, diagram)
}

/// Self-contained Markdown architecture report (overview, module map, hotspots,
/// complexity table, diagrams as Mermaid fences).
pub fn markdown_report(index: &Index, analysis: &Analysis) -> String {
    report::markdown(index, analysis, None)
}

/// Optional Git provenance is resolved only for a user-requested report.
/// The pure renderer remains available to callers with an in-memory index.
pub fn checkout_report(root: &std::path::Path, index: &Index, analysis: &Analysis) -> String {
    let head = crate::changes::revision(root, "HEAD").ok();
    report::markdown(index, analysis, head.as_deref())
}
