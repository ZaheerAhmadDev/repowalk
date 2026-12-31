//! Graph rendering (F3 / batch B3): egui_graphs adapter with zoom-aware
//! real-name labels, module clustering, confidence/kind/module filters, a
//! search-to-highlight box, and honest empty/capped states.
//!
//! v1 graph by RSK-19; v2 upgrade owned by GRAPH-06. Node size = fan-in, color =
//! module, and every non-`Exact` edge stays dashed with a `?` (honesty R-20).
use eframe::egui;
use egui_graphs::{DisplayEdge, DisplayNode, DrawContext, EdgeProps, Graph, Node, NodeProps};
use petgraph::graph::DefaultIx;
use petgraph::stable_graph::{NodeIndex, StableGraph};
use petgraph::Directed;
use repowalk_core::model::{Confidence, EdgeKind, Index, Symbol};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::app::{App, TracePick};
use crate::graph::filter::{self, BuildSig, ConfidenceFilter, GraphLayout, GraphUiState, NODE_CAP};
use crate::theme;

/// Node payload: everything the custom shape needs to draw honestly.
///
/// `label` is always a **real name** (symbol name or file path), never an id;
/// `short` is the low-zoom abbreviation. Ids live only in the hover tooltip.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NodeInfo {
    /// Symbol id, `file:<path>` for file nodes, or `cluster:<module>`.
    pub id: String,
    /// Full real name (symbol name / file path / module).
    pub label: String,
    /// Short name for low zoom (leaf segment, truncated).
    pub short: String,
    pub module: String,
    pub fan_in: usize,
    pub entrypoint: bool,
    /// True when this node stands in for a collapsed module.
    pub is_cluster: bool,
    /// Distinct members represented by a cluster node (1 for normal nodes).
    pub cluster_size: usize,
    /// File flagged as a god-file/over-connected file (v2 metrics emphasis).
    pub god: bool,
}

impl std::fmt::Display for NodeInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// Edge payload: dashed when the resolver was not Exact (honest edges, §4.4).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EdgeInfo {
    pub dashed: bool,
    pub kind: EdgeKind,
    pub confidence: Confidence,
}

impl std::fmt::Display for EdgeInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("")
    }
}

/// size = fan-in (plan §4.4): r = 5 + 2·√fan_in, capped.
pub fn node_radius(fan_in: usize) -> f32 {
    (5.0 + 2.0 * (fan_in as f32).sqrt()).min(26.0)
}

/// Cluster super-node radius grows with the number of collapsed members.
pub fn cluster_radius(size: usize) -> f32 {
    (9.0 + 3.0 * (size as f32).sqrt()).min(40.0)
}

/// Node sized by fan-in, colored by module, ring-marked entrypoints; clusters
/// draw as a rounded box. Fill stays on SURFACE_E3 so every node reads as the
/// same kind of object; module color moves to the border.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WalkNodeShape {
    #[serde(default)]
    hide_caption: bool,
    pub pos: egui::Pos2,
    pub radius: f32,
    pub color: egui::Color32,
    pub label: String,
    pub short: String,
    pub entrypoint: bool,
    pub dimmed: bool,
    pub selected: bool,
    pub hovered: bool,
    pub is_cluster: bool,
    pub cluster_size: usize,
    pub god: bool,
}

impl From<NodeProps<NodeInfo>> for WalkNodeShape {
    fn from(p: NodeProps<NodeInfo>) -> Self {
        let is_cluster = p.payload.is_cluster;
        WalkNodeShape {
            hide_caption: false,
            pos: p.location(),
            radius: if is_cluster {
                cluster_radius(p.payload.cluster_size)
            } else {
                node_radius(p.payload.fan_in)
            },
            color: theme::module_color(&p.payload.module),
            label: p.payload.label.clone(),
            short: p.payload.short.clone(),
            entrypoint: p.payload.entrypoint,
            dimmed: false,
            selected: p.selected,
            hovered: p.hovered,
            is_cluster,
            cluster_size: p.payload.cluster_size,
            god: p.payload.god,
        }
    }
}

impl DisplayNode<NodeInfo, EdgeInfo, Directed, DefaultIx> for WalkNodeShape {
    fn is_inside(&self, pos: egui::Pos2) -> bool {
        (pos - self.pos).length() <= self.radius
    }

    fn closest_boundary_point(&self, dir: egui::Vec2) -> egui::Pos2 {
        self.pos + dir.normalized() * self.radius
    }

    fn shapes(&mut self, ctx: &DrawContext) -> Vec<egui::Shape> {
        let mut res = Vec::new();
        let center = ctx.meta.canvas_to_screen_pos(self.pos);
        let radius = ctx.meta.canvas_to_screen_size(self.radius);
        let zoom = ctx.meta.zoom;
        let lit = !self.dimmed && (self.selected || self.hovered);

        let (fill, border, label_color) = if self.dimmed {
            let dim = theme::dim_alpha(90);
            (dim, dim, theme::text_muted())
        } else {
            let label = if lit {
                theme::text_primary()
            } else {
                theme::text_secondary()
            };
            (theme::surface_e3(), self.color, label)
        };

        // Zoom-aware level of detail. Full name on hover/selection or when
        // zoomed in; short name at low zoom; hidden when unreadable. Clusters
        // keep their "module (n)" caption longer because they carry meaning.
        let caption: Option<String> = if !lit && (self.hide_caption || self.dimmed) {
            None
        } else if self.is_cluster {
            if lit || zoom >= 0.45 {
                let name = if lit || zoom >= 0.8 {
                    self.label.as_str()
                } else {
                    self.short.as_str()
                };
                Some(format!("{name} ({})", self.cluster_size))
            } else {
                None
            }
        } else if lit || zoom >= ZOOM_FULL {
            Some(self.label.clone())
        } else if zoom >= ZOOM_SHORT {
            Some(self.short.clone())
        } else {
            None
        };

        if self.is_cluster {
            let rect = egui::Rect::from_center_size(center, egui::vec2(radius * 2.2, radius * 1.5));
            let cr = egui::CornerRadius::same(theme::CORNER_MD);
            res.push(egui::Shape::rect_filled(
                rect,
                cr,
                theme::with_alpha(self.color, if self.dimmed { 24 } else { 46 }),
            ));
            res.push(egui::Shape::rect_stroke(
                rect,
                cr,
                egui::Stroke::new(1.5, border),
                egui::StrokeKind::Inside,
            ));
            if lit {
                res.push(egui::Shape::rect_stroke(
                    rect.expand(2.0),
                    egui::CornerRadius::same(theme::CORNER_MD + 1),
                    egui::Stroke::new(2.0, theme::accent()),
                    egui::StrokeKind::Outside,
                ));
            }
            if let Some(text) = caption {
                let galley = ctx.painter.layout_no_wrap(
                    text,
                    egui::FontId::new(theme::FONT_SMALL, egui::FontFamily::Monospace),
                    label_color,
                );
                let pos = rect.center() - galley.size() * 0.5;
                res.push(egui::epaint::TextShape::new(pos, galley, label_color).into());
            }
            return res;
        }

        // Subtle accent halo behind selected / hovered nodes.
        if lit {
            res.push(egui::Shape::circle_filled(
                center,
                radius + 4.0,
                theme::accent_subtle(35),
            ));
        }

        res.push(
            egui::epaint::CircleShape {
                center,
                radius,
                fill,
                stroke: egui::Stroke::new(1.5, border),
            }
            .into(),
        );

        // Entrypoint affordance: consistent outer ring, ACCENT when lit.
        if self.entrypoint {
            let ring = if self.dimmed {
                border
            } else {
                theme::accent().gamma_multiply(0.75)
            };
            res.push(egui::Shape::circle_stroke(
                center,
                radius + 5.0,
                egui::Stroke::new(1.5, ring),
            ));
        }

        // God-file emphasis: a small WARNING dot on the node's shoulder.
        if self.god && !self.dimmed {
            res.push(egui::Shape::circle_filled(
                center + egui::vec2(radius * 0.7, -radius * 0.7),
                2.5,
                theme::warning(),
            ));
        }

        // Selection / hover: crisp 2px ACCENT ring on top of the halo.
        if lit {
            res.push(egui::Shape::circle_stroke(
                center,
                radius + 1.5,
                egui::Stroke::new(2.0, theme::accent()),
            ));
        }

        // Label below the node in monospace, small; muted when dimmed.
        if let Some(text) = caption {
            let galley = ctx.painter.layout_no_wrap(
                text,
                egui::FontId::new(theme::FONT_SMALL, egui::FontFamily::Monospace),
                label_color,
            );
            let half = galley.size() * 0.5;
            let origin = center + egui::vec2(-half.x, radius + theme::space_1());
            res.push(egui::Shape::rect_filled(
                egui::Rect::from_min_size(origin, galley.size()).expand(2.),
                theme::CORNER_SM,
                theme::with_alpha(theme::bg_base(), 238),
            ));
            let shape = egui::epaint::TextShape::new(origin, galley, label_color);
            res.push(shape.into());
        }
        res
    }

    fn update(&mut self, state: &NodeProps<NodeInfo>) {
        // Fan-in / module color / LOD strings are baked at build time; the graph
        // is rebuilt whenever its signature changes, so only live geometry and
        // interaction state move here.
        self.pos = state.location();
        self.selected = state.selected;
        self.hovered = state.hovered;
    }
}

/// Below this zoom only short labels are drawn.
const ZOOM_FULL: f32 = 1.15;
/// Below this zoom no labels are drawn (glyphs would be unreadable).
const ZOOM_SHORT: f32 = 0.32;

/// egui_graphs custom id: keys the persisted layout state and (pan/zoom)
/// metadata for the one graph view in the app. Keep in sync with `with_id`.
const GRAPH_ID: &str = "repowalk-graph";
/// The layered view keeps its own crate id, so its layout/pan/zoom state never
/// clobbers the force view's — switching layouts restores the framing you left.
const GRAPH_ID_LAYERED: &str = "repowalk-graph-layered";
/// U3: how long the search-focus ring takes to expand and fade.
const PULSE_SECONDS: f64 = 0.65;

// ── Interaction knobs (B5-03) ───────────────────────────────────────────────
//
// egui_graphs 0.32 already provides node drag (`SettingsInteraction::
// with_dragging_enabled`, which implicitly enables node clicking + hover),
// primary-drag pan over empty space, and zoom (Ctrl+wheel / pinch). The
// click-vs-drag threshold inside the crate rides on egui's click decision, so
// a sub-threshold press keeps counting as a click (selection stays intact).
// What the crate does NOT do out of the box here: select nodes for us
// (`with_node_selection_enabled` was off, so the app's selection reader saw
// nothing), and the Fruchterman–Reingold layout never stops stepping, which
// would shove a dragged node back onto nearby nodes forever. So we enable
// selection + dragging, and freeze the simulation once it has settled — after
// that, nodes stay exactly where the user drags them (B5-03).

/// Hard cap on simulation steps before the force layout freezes regardless of
/// displacement (no endless CPU burn on a stubborn layout). The crate's force
/// layout has no centering force, so sparse/disconnected graphs keep drifting
/// outward forever and never satisfy the settle threshold — the cap is what
/// actually stops them.
pub const LAYOUT_STEPS_CAP: u64 = 180;
/// Freeze only after this many steps, so the initial spread has a chance to
/// act before we pin everything down.
pub const LAYOUT_SETTLE_MIN_STEPS: u64 = 90;
/// Average per-node displacement (graph units) under which the layout counts
/// as settled.
pub const LAYOUT_SETTLE_AVG: f32 = 0.25;

/// Pure freeze predicate: settled (few steps done + tiny average movement) or
/// the hard cap. Note `None` displacement (never measured) never freezes.
pub fn layout_should_freeze(steps: u64, avg_displacement: Option<f32>) -> bool {
    if steps >= LAYOUT_STEPS_CAP {
        return true;
    }
    steps >= LAYOUT_SETTLE_MIN_STEPS && avg_displacement.is_some_and(|avg| avg < LAYOUT_SETTLE_AVG)
}

/// Pure fit-to-rect transform using the crate's metadata semantics
/// (`screen = pan + canvas·zoom`): `screen = pan + canvas_pos·zoom`. Returns
/// `None` for empty/invalid input (never a wild zoom).
#[cfg(test)]
pub fn fit_pan_zoom(
    bounds: egui::Rect,
    canvas: egui::Vec2,
    padding: f32,
) -> Option<(f32, egui::Vec2)> {
    let dim = bounds.size();
    let ok = dim.x.is_finite()
        && dim.y.is_finite()
        && dim.x > 0.0
        && dim.y > 0.0
        && canvas.x.is_finite()
        && canvas.y.is_finite()
        && canvas.x > 0.0
        && canvas.y > 0.0;
    if !ok {
        return None;
    }
    let size = dim * (1.0 + padding).max(1.0);
    let zoom = (canvas.x / size.x).min(canvas.y / size.y);
    if !zoom.is_finite() || zoom <= 0.0 {
        return None;
    }
    Some((zoom, canvas * 0.5 - bounds.center().to_vec2() * zoom))
}

/// Whether the user has manually panned/zoomed/moved a node since the last
/// (re)build — auto-fit defers to manual framing. egui temp memory.
#[derive(Clone, Debug, Default, PartialEq)]
struct NavFlags {
    user_adjusted: bool,
}

fn nav_flags_id() -> egui::Id {
    egui::Id::unique("repowalk_graph_nav_flags")
}

fn load_nav_flags(ui: &egui::Ui) -> NavFlags {
    ui.ctx()
        .data_mut(|d| d.get_temp::<NavFlags>(nav_flags_id()))
        .unwrap_or_default()
}

fn save_nav_flags(ui: &egui::Ui, flags: NavFlags) {
    ui.ctx().data_mut(|d| d.insert_temp(nav_flags_id(), flags));
}

/// U3: key + seconds for the search-focus ring (id, layout, start time).
fn pulse_key() -> egui::Id {
    egui::Id::unique("graph-focus-pulse")
}

/// Whether the search-focus ring is still animating (drives `request_repaint`).
pub fn pulse_active(ctx: &egui::Context) -> bool {
    if crate::theme::reduced_motion() {
        return false;
    }
    let Some((_, _, start)) =
        ctx.data(|d| d.get_temp::<(String, crate::graph::filter::GraphLayout, f64)>(pulse_key()))
    else {
        return false;
    };
    let now = ctx.input(|i| i.time);
    now >= start && (now - start) < PULSE_SECONDS
}

/// Seed every node on a deterministic golden-angle spiral around the origin.
///
/// egui_graphs builds nodes at `(0,0)`, and the force step divides by the
/// distance between nodes: with every distance zero, no node ever moves. The
/// graph then draws as a single dot with all twelve labels stacked on it
/// ("12 nodes" in the legend, one visible blob). Positions only need to be
/// *distinct* for the layout to take over; deriving them from the sorted ids
/// keeps the start stable across rebuilds.
pub fn seed_positions(g: &mut WalkGraph) {
    let mut nodes: Vec<(String, NodeIndex<DefaultIx>)> = g
        .g()
        .node_indices()
        .map(|i| {
            let id = g
                .g()
                .node_weight(i)
                .map(|n| n.payload().id.clone())
                .unwrap_or_default();
            (id, i)
        })
        .collect();
    if nodes.is_empty() {
        return;
    }
    nodes.sort_by(|a, b| a.0.cmp(&b.0));
    let total = nodes.len() as f32;
    let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
    let radius = 80.0 + 26.0 * total.sqrt();
    for (i, (_, idx)) in nodes.into_iter().enumerate() {
        let angle = i as f32 * golden;
        let ring = 0.72 + 0.28 * ((i % 4) as f32 / 3.0);
        let pos = egui::pos2(angle.cos() * radius * ring, angle.sin() * radius * ring);
        if let Some(node) = g.node_mut(idx) {
            node.set_location(pos);
        }
    }
}

/// Extremes of node **centers** plus the fixed per-side allowances (node
/// radius, cluster half-extent, and the label strip below a node).
///
/// The allowances do not scale with the positions, which is why a plain
/// fit on the node bounds left the outermost labels a few pixels outside the
/// canvas.
fn node_extents(g: &WalkGraph) -> Option<(egui::Rect, egui::Vec2, egui::Vec2)> {
    if g.g().node_count() == 0 {
        return None;
    }
    let mut pos = egui::Rect::NOTHING;
    let mut extra_min = egui::Vec2::ZERO;
    let mut extra_max = egui::Vec2::ZERO;
    for n in g.g().node_weights() {
        let d = n.display();
        let (hx, hy) = if d.is_cluster {
            (d.radius * 1.1, d.radius * 0.75)
        } else {
            (d.radius, d.radius)
        };
        pos.min.x = pos.min.x.min(n.location().x);
        pos.min.y = pos.min.y.min(n.location().y);
        pos.max.x = pos.max.x.max(n.location().x);
        pos.max.y = pos.max.y.max(n.location().y);
        extra_min.x = extra_min.x.max(hx);
        extra_min.y = extra_min.y.max(hy);
        extra_max.x = extra_max.x.max(hx);
        // Label allowance is below the node only (see `frame_positions`).
        extra_max.y = extra_max.y.max(hy + 34.0);
    }
    Some((pos, extra_min, extra_max))
}

/// Scale and offset that place node **centers** so the node bounds — the
/// centers' span plus the fixed radius/label allowances — fit inside `canvas`
/// with padding and end up centered there.
///
/// Returns `None` for degenerate input. A zero span keeps scale 1 (a lone node
/// should not be blown up to fill the viewport).
fn frame_positions(
    span: egui::Vec2,
    extra_min: egui::Vec2,
    extra_max: egui::Vec2,
    canvas: egui::Vec2,
) -> Option<(f32, egui::Vec2)> {
    if !canvas.x.is_finite() || !canvas.y.is_finite() || canvas.x <= 0.0 || canvas.y <= 0.0 {
        return None;
    }
    const PADDING: f32 = 0.08;
    let room = canvas / (1.0 + PADDING) - extra_min - extra_max;
    // A column (or row) of stacked nodes has no span on one axis; keep design
    // scale for that axis instead of dividing by zero.
    let fits = |room: f32, span: f32| (room > 0.0 && span > 0.0).then_some(room / span);
    let scale = match (fits(room.x, span.x), fits(room.y, span.y)) {
        (Some(x), Some(y)) => x.min(y),
        (Some(x), None) => x,
        (None, Some(y)) => y,
        (None, None) => 1.0,
    };
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    // Offset is the canvas-space image of the span's center. Center the
    // *node bounds* (including the label allowance), not just the centers.
    let offset = canvas * 0.5 - (extra_max - extra_min) * 0.5;
    Some((scale, offset))
}

// The library lays out a forest on one very wide row. Keep its level order
// and family order, wrapping each level to fit the canvas aspect ratio.
fn wrap_levels(g: &mut WalkGraph, size: egui::Vec2) {
    let mut nodes: Vec<_> = g
        .g()
        .node_indices()
        .map(|id| (id, g.g()[id].location()))
        .collect();
    nodes.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
    let columns = ((nodes.len() as f32 * size.x / size.y.max(1.) * 0.72)
        .sqrt()
        .ceil() as usize)
        .max(2);
    let mut row = 0.;
    for level in nodes.chunk_by(|a, b| (a.1.y - b.1.y).abs() < 0.1) {
        for line in level.chunks(columns) {
            for (col, (id, _)) in line.iter().enumerate() {
                let x = col as f32 - (line.len() as f32 - 1.) / 2.;
                g.node_mut(*id)
                    .unwrap()
                    .set_location(egui::pos2(x * 110., row * 76.));
            }
            row += 1.;
        }
        row += 0.35;
    }
}

// Resolve collisions in screen points. Selection, hover and hubs take
// precedence. Retest after every pan, zoom or drag, bounded by NODE_CAP.
fn place_captions(ui: &egui::Ui, g: &mut WalkGraph, id: &str) {
    let meta = egui_graphs::MetadataFrame::new(Some(id.to_owned())).load(ui);
    let mut order: Vec<_> = g.g().node_indices().collect();
    order.sort_by_key(|&i| {
        let n = &g.g()[i];
        let d = n.display();
        (
            d.dimmed,
            !d.hovered,
            !d.selected,
            !d.is_cluster,
            std::cmp::Reverse(n.payload().fan_in),
        )
    });
    let limit = if meta.zoom < 0.65 {
        12
    } else if meta.zoom < 0.95 {
        32
    } else {
        usize::MAX
    };
    let mut used = Vec::new();
    for i in order {
        let node = g.node_mut(i).unwrap();
        let center = meta.canvas_to_screen_pos(node.location());
        let d = node.display_mut();
        let label = if meta.zoom >= ZOOM_FULL || d.selected || d.hovered || d.is_cluster {
            &d.label
        } else {
            &d.short
        };
        let width = label.chars().count() as f32 * 7. + if d.is_cluster { 52. } else { 10. };
        let r = egui::Rect::from_center_size(
            center
                + egui::vec2(
                    0.,
                    if d.is_cluster {
                        0.
                    } else {
                        d.radius * meta.zoom + 10.
                    },
                ),
            egui::vec2(width, 20.),
        );
        d.hide_caption =
            d.dimmed || used.len() >= limit || used.iter().any(|&other| r.intersects(other));
        if !d.hide_caption {
            used.push(r);
        }
    }
}

/// Fit positions and shrink node geometry only on crowded canvases.
fn normalize_positions(ui: &mut egui::Ui, g: &mut WalkGraph, canvas: egui::Vec2, id: &str) {
    let Some((pos, extra_min, extra_max)) = node_extents(g) else {
        return;
    };
    let Some((scale, offset)) = frame_positions(pos.size(), extra_min, extra_max, canvas) else {
        return;
    };
    let center = pos.center();
    // Dense forests and force clouds need space along the long axis too.
    // A bounded stretch keeps small components recognizable.
    let room = canvas / 1.08 - extra_min - extra_max;
    let stretch = |space: f32, span: f32| {
        if g.node_count() > 60 && span > 0. {
            (space / span).clamp(scale, scale * 1.9)
        } else {
            scale
        }
    };
    let sx = stretch(room.x, pos.width());
    let sy = stretch(room.y, pos.height());
    let zoom = (canvas.x * canvas.y / (g.node_count().max(1) as f32 * 4400.))
        .sqrt()
        .clamp(0.35, 1.);
    let indices: Vec<_> = g.g().node_indices().collect();
    for idx in indices {
        if let Some(node) = g.node_mut(idx) {
            let p = node.location();
            node.set_location(egui::pos2(
                (offset.x + (p.x - center.x) * sx) / zoom,
                (offset.y + (p.y - center.y) * sy) / zoom,
            ));
        }
    }

    let mut meta = egui_graphs::MetadataFrame::new(Some(id.to_string())).load(ui);
    meta.zoom = zoom;
    meta.pan = egui::Vec2::ZERO;
    meta.save(ui);
}

fn framed_size_id(id: &str) -> egui::Id {
    egui::Id::unique(("repowalk_graph_framed", id))
}

fn framed_size(ui: &egui::Ui, id: &str) -> Option<egui::Vec2> {
    ui.ctx().data(|d| d.get_temp(framed_size_id(id)))
}

fn set_framed_size(ui: &egui::Ui, id: &str, size: egui::Vec2) {
    ui.ctx()
        .data_mut(|d| d.insert_temp(framed_size_id(id), size));
}

/// Point the persisted force-layout state at a fresh, running simulation
/// (used after a graph rebuild and by the legend's `relayout` control).
pub fn arm_layout(ui: &mut egui::Ui) {
    let mut st = egui_graphs::get_layout_state::<egui_graphs::FruchtermanReingoldState>(
        ui,
        Some(GRAPH_ID.to_string()),
    );
    st.is_running = true;
    st.step_count = 0;
    st.last_avg_displacement = None;
    egui_graphs::set_layout_state::<egui_graphs::FruchtermanReingoldState>(
        ui,
        st,
        Some(GRAPH_ID.to_string()),
    );
    save_nav_flags(ui, NavFlags::default());
}

/// (Re)run the layered/hierarchical pass. The crate's tree layout places nodes
/// once per `triggered = false`, so this is both "switch to layered" and
/// "relayout" for that view. Row/column spacing is set for our node radii
/// (5–26px), not the crate's tight defaults.
pub fn arm_layered(ui: &mut egui::Ui) {
    let mut st = egui_graphs::get_layout_state::<egui_graphs::LayoutStateHierarchical>(
        ui,
        Some(GRAPH_ID_LAYERED.to_string()),
    );
    st.triggered = false;
    st.orientation = egui_graphs::LayoutHierarchicalOrientation::TopDown;
    st.row_dist = 96.0;
    st.col_dist = 120.0;
    st.center_parent = true;
    egui_graphs::set_layout_state::<egui_graphs::LayoutStateHierarchical>(
        ui,
        st,
        Some(GRAPH_ID_LAYERED.to_string()),
    );
    save_nav_flags(ui, NavFlags::default());
}

/// Arm whichever layout the reader picked.
pub fn arm_layout_for(ui: &mut egui::Ui, layout: GraphLayout) {
    match layout {
        GraphLayout::Connections => {}
        GraphLayout::Force => arm_layout(ui),
        GraphLayout::Layered => arm_layered(ui),
    }
}

/// Straight edge; dashed + `?` badge when the resolver was not Exact.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WalkEdgeShape {
    pub dashed: bool,
    pub kind: EdgeKind,
    pub dimmed: bool,
    pub selected: bool,
}

impl From<EdgeProps<EdgeInfo>> for WalkEdgeShape {
    fn from(p: EdgeProps<EdgeInfo>) -> Self {
        WalkEdgeShape {
            dashed: p.payload.dashed,
            kind: p.payload.kind,
            dimmed: false,
            selected: p.selected,
        }
    }
}

impl DisplayEdge<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape> for WalkEdgeShape {
    fn is_inside(
        &self,
        start: &Node<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape>,
        end: &Node<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape>,
        pos: egui::Pos2,
    ) -> bool {
        let (a, b) = (start.location(), end.location());
        let ab = b - a;
        let t = ((pos - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
        let closest = a + ab * t;
        (pos - closest).length() <= 6.0
    }

    fn shapes(
        &mut self,
        start: &Node<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape>,
        end: &Node<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape>,
        ctx: &DrawContext,
    ) -> Vec<egui::Shape> {
        let a = ctx.meta.canvas_to_screen_pos(start.location());
        let b = ctx.meta.canvas_to_screen_pos(end.location());

        // Kind → color: calls stay neutral, imports get the INFO tint; both at
        // ~55% alpha so edges recede behind nodes (figure/ground).
        let alpha = if ctx.meta.zoom < 0.7 { 66 } else { 140 };
        let (base, badge) = match self.kind {
            EdgeKind::Call => (
                theme::with_alpha(theme::text_secondary(), alpha),
                theme::text_secondary(),
            ),
            EdgeKind::Import => (theme::with_alpha(theme::info(), alpha), theme::info()),
        };
        let (color, width) = if self.dimmed {
            (theme::dim_alpha(55), 1.0)
        } else if self.selected {
            (theme::accent(), 1.8)
        } else {
            (base, 1.4)
        };
        let stroke = egui::Stroke::new(width, color);
        let mut res = Vec::new();
        if self.dashed {
            res.extend(egui::Shape::dashed_line(&[a, b], stroke, 6.0, 5.0));
            if !self.dimmed && (ctx.meta.zoom > 0.75 || self.selected) {
                let galley = ctx.painter.layout_no_wrap(
                    "?".to_string(),
                    egui::FontId::new(theme::FONT_SMALL, egui::FontFamily::Monospace),
                    badge,
                );
                let mid = (a.to_vec2() + b.to_vec2()) * 0.5;
                let text = egui::epaint::TextShape::new(
                    egui::Pos2::ZERO + mid - galley.size() * 0.5,
                    galley,
                    badge,
                );
                res.push(text.into());
            }
        } else {
            res.push(egui::Shape::line_segment([a, b], stroke));
        }
        if !self.dimmed && a.distance(b) > 34. {
            let dir = (b - a).normalized();
            let tip = b - dir * (end.display().radius * ctx.meta.zoom + 1.);
            let wing = dir.rot90() * 3.;
            res.push(egui::Shape::convex_polygon(
                vec![tip, tip - dir * 7. + wing, tip - dir * 7. - wing],
                color,
                egui::Stroke::NONE,
            ));
        }
        res
    }

    fn update(&mut self, state: &EdgeProps<EdgeInfo>) {
        // Confidence tiers are fixed per edge at build time; only selection
        // highlight is live.
        self.selected = state.selected;
    }
}

pub type WalkGraph = Graph<NodeInfo, EdgeInfo, Directed, DefaultIx, WalkNodeShape, WalkEdgeShape>;

// ── Persistent view state (egui temp memory) ────────────────────────────────

fn state_id() -> egui::Id {
    egui::Id::unique("repowalk_graph_ui_state")
}

/// Load the remembered filter/cluster state for this graph view.
pub fn load_state(ctx: &egui::Context) -> GraphUiState {
    ctx.data(|d| d.get_temp::<GraphUiState>(state_id()))
        .unwrap_or_default()
}

/// Store the filter/cluster state so the next frame (and `interaction`) sees it.
pub fn save_state(ctx: &egui::Context, state: GraphUiState) {
    ctx.data_mut(|d| d.insert_temp(state_id(), state));
}

// ── Build ───────────────────────────────────────────────────────────────────

/// Everything that steers a rebuild (folded into [`BuildSig`] by the caller).
pub struct BuildParams<'a> {
    pub calls: bool,
    pub imports: bool,
    pub confidence: ConfidenceFilter,
    pub module: Option<&'a str>,
    pub path: &'a str,
    pub directory: &'a str,
    pub language: Option<&'a str>,
    pub focus_target: Option<&'a str>,
    pub symbol_kind: Option<repowalk_core::model::SymbolKind>,
    pub collapsed: &'a BTreeSet<String>,
    pub god_files: &'a BTreeSet<String>,
    pub cap: usize,
}

/// The built graph plus honest counts for the caps banner.
pub struct BuiltGraph {
    network: std::sync::Arc<super::connections::Network>,
    pub graph: WalkGraph,
    pub total_nodes: usize,
    pub shown_nodes: usize,
    pub truncated: bool,
}

/// Internal per-display-node accumulator.
#[derive(Clone)]
struct NodeMeta {
    module: String,
    label: String,
    short: String,
    entrypoint: bool,
    god: bool,
    is_cluster: bool,
}

/// Descriptor for one raw node id (symbol / file), before clustering.
struct RawInfo {
    module: String,
    label: String,
    short: String,
    entrypoint: bool,
    god: bool,
}

/// The repo-relative path an endpoint stands for: a symbol's file, a bare
/// `file:` node's path, or the raw id.
fn endpoint_path<'a>(id: &'a str, sym_of: &BTreeMap<&str, &'a Symbol>) -> &'a str {
    sym_of
        .get(id)
        .map(|s| s.file.as_str())
        .or_else(|| id.strip_prefix("file:"))
        .unwrap_or(id)
}

/// Filters shared by every endpoint, excluding the directory scope (so a
/// crossing edge can still contribute its in-scope endpoint).
fn endpoint_kept_base(
    id: &str,
    sym_of: &BTreeMap<&str, &Symbol>,
    languages: &BTreeMap<&str, &str>,
    p: &BuildParams<'_>,
) -> bool {
    let sym = sym_of.get(id).copied();
    let path = endpoint_path(id, sym_of);
    filter::path_kept(path, p.path)
        && p.language
            .is_none_or(|lang| languages.get(path) == Some(&lang))
        && filter::symbol_kind_kept(sym.map(|s| s.kind), p.symbol_kind)
}

fn endpoint_kept(
    id: &str,
    sym_of: &BTreeMap<&str, &Symbol>,
    languages: &BTreeMap<&str, &str>,
    p: &BuildParams<'_>,
) -> bool {
    endpoint_kept_base(id, sym_of, languages, p)
        && filter::path_kept(endpoint_path(id, sym_of), p.directory)
}

fn raw_info(
    raw: &str,
    sym_of: &BTreeMap<&str, &Symbol>,
    entry_files: &BTreeSet<&str>,
    god: &BTreeSet<String>,
) -> RawInfo {
    if let Some(path) = raw.strip_prefix("file:") {
        RawInfo {
            module: App::module_of(path),
            label: path.to_string(),
            short: basename(path),
            entrypoint: entry_files.contains(path),
            god: god.contains(path),
        }
    } else if let Some(sym) = sym_of.get(raw) {
        RawInfo {
            module: App::module_of(&sym.file),
            label: sym.name.clone(),
            short: short_label(&sym.name),
            entrypoint: entry_files.contains(sym.file.as_str()),
            god: god.contains(&sym.file),
        }
    } else {
        RawInfo {
            module: "(root)".to_string(),
            label: raw.to_string(),
            short: short_label(raw),
            entrypoint: false,
            god: false,
        }
    }
}

/// Map a raw id to its display node, applying the collapse set, and fold the
/// member's attributes into the display node's accumulated metadata.
fn ensure_node(
    raw: &str,
    info: &RawInfo,
    p: &BuildParams<'_>,
    meta: &mut BTreeMap<String, NodeMeta>,
    members: &mut BTreeMap<String, BTreeSet<String>>,
) -> String {
    let cluster = (p.focus_target != Some(raw) && p.directory != info.module)
        .then(|| filter::cluster_key(&info.module, p.collapsed))
        .flatten();
    match cluster {
        Some(cluster) => {
            members
                .entry(cluster.clone())
                .or_default()
                .insert(raw.to_string());
            let m = meta.entry(cluster.clone()).or_insert_with(|| NodeMeta {
                module: info.module.clone(),
                label: info.module.clone(),
                short: short_label(&info.module),
                entrypoint: false,
                god: false,
                is_cluster: true,
            });
            m.entrypoint |= info.entrypoint;
            m.god |= info.god;
            cluster
        }
        None => {
            let m = meta.entry(raw.to_string()).or_insert_with(|| NodeMeta {
                module: info.module.clone(),
                label: info.label.clone(),
                short: info.short.clone(),
                entrypoint: false,
                god: false,
                is_cluster: false,
            });
            m.entrypoint |= info.entrypoint;
            m.god |= info.god;
            raw.to_string()
        }
    }
}

/// Build the call+import graph from the index.
///
/// Drops `Unresolved` edges (no trustworthy endpoint), applies the kind,
/// confidence and module filters, reroutes collapsed modules to super-nodes,
/// and — when the node count would exceed `cap` — keeps the focus and top-fan-in nodes
/// and reports `truncated`. Node and edge order is deterministic.
pub fn build_graph(idx: &Index, p: &BuildParams) -> BuiltGraph {
    let entry_files: BTreeSet<&str> = idx
        .files
        .iter()
        .filter(|f| f.is_entrypoint)
        .map(|f| f.path.as_str())
        .collect();
    let lookup = repowalk_core::flow::CallerLookup::new(idx);
    let sym_of = lookup.symbols();

    let languages: BTreeMap<_, _> = idx
        .files
        .iter()
        .map(|f| (f.path.as_str(), f.lang.as_str()))
        .collect();
    let mut meta: BTreeMap<String, NodeMeta> = BTreeMap::new();
    let mut members: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut edges: BTreeMap<(String, String), (EdgeKind, Confidence)> = BTreeMap::new();

    for e in &idx.edges {
        if e.confidence == Confidence::Unresolved {
            continue;
        }
        if !filter::kind_kept(e.kind, p.calls, p.imports) {
            continue;
        }
        if !p.confidence.keeps(e.confidence) {
            continue;
        }
        let caller = lookup
            .owner(&e.caller, e.line)
            .map_or(e.caller.as_str(), |s| s.id.as_str());
        // Imports use bare paths in the core index. Only resolve a raw
        // endpoint to a file when that exact path exists in this checkout.
        let file_key = |raw: &str| {
            (languages.contains_key(raw) && !sym_of.contains_key(raw))
                .then(|| format!("file:{raw}"))
        };
        let caller_key = file_key(caller);
        let callee_key = file_key(&e.callee);
        let caller = caller_key.as_deref().unwrap_or(caller);
        let callee = callee_key.as_deref().unwrap_or(&e.callee);
        if !endpoint_kept_base(caller, sym_of, &languages, p)
            || !endpoint_kept_base(callee, sym_of, &languages, p)
        {
            continue;
        }
        let a_info = raw_info(caller, sym_of, &entry_files, p.god_files);
        let b_info = raw_info(callee, sym_of, &entry_files, p.god_files);
        if let Some(m) = p.module {
            if a_info.module != m || b_info.module != m {
                continue;
            }
        }
        // Directory scope: an edge is drawn only when both endpoints are in
        // scope, but a crossing edge still contributes its in-scope endpoint
        // as a node (closing a folder must not blank the canvas).
        let a_in = filter::path_kept(endpoint_path(caller, sym_of), p.directory);
        let b_in = filter::path_kept(endpoint_path(callee, sym_of), p.directory);
        if !a_in && !b_in {
            continue;
        }
        let a = a_in.then(|| ensure_node(caller, &a_info, p, &mut meta, &mut members));
        let b = b_in.then(|| ensure_node(callee, &b_info, p, &mut meta, &mut members));
        if let (Some(a), Some(b)) = (a, b) {
            if a != b {
                edges.entry((a, b)).or_insert((e.kind, e.confidence));
            }
        }
    }

    // Keep an explicitly requested indexed node even if it has no visible edges.
    if let Some(id) = p.focus_target.filter(|&id| {
        (p.calls || p.imports)
            && (sym_of.contains_key(id)
                || id
                    .strip_prefix("file:")
                    .is_some_and(|path| languages.contains_key(path)))
            && endpoint_kept(id, sym_of, &languages, p)
    }) {
        let info = raw_info(id, sym_of, &entry_files, p.god_files);
        if p.module.is_none_or(|module| module == info.module) {
            ensure_node(id, &info, p, &mut meta, &mut members);
        }
    }

    // Fan-in over deduplicated display edges.
    let mut fan_in: BTreeMap<String, usize> = BTreeMap::new();
    for (_, callee) in edges.keys() {
        *fan_in.entry(callee.clone()).or_insert(0) += 1;
    }

    // Keep the focus, then rank by fan-in and id.
    let total_nodes = meta.len();
    let mut keep: BTreeSet<String> = meta.keys().cloned().collect();
    let mut truncated = false;
    if p.cap > 0 && keep.len() > p.cap {
        let mut ranked: Vec<(bool, usize, String)> = keep
            .iter()
            .map(|id| {
                (
                    p.focus_target == Some(id.as_str()),
                    fan_in.get(id).copied().unwrap_or(0),
                    id.clone(),
                )
            })
            .collect();
        ranked.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        ranked.truncate(p.cap);
        keep = ranked.into_iter().map(|(_, _, id)| id).collect();
        truncated = true;
    }

    let mut pet = StableGraph::<NodeInfo, EdgeInfo, Directed>::new();
    let mut nodes_of: BTreeMap<String, NodeIndex<DefaultIx>> = BTreeMap::new();
    for id in &keep {
        let m = &meta[id];
        let cluster_size = members.get(id).map_or(1, |s| s.len());
        let n = pet.add_node(NodeInfo {
            id: id.clone(),
            label: m.label.clone(),
            short: m.short.clone(),
            module: m.module.clone(),
            fan_in: fan_in.get(id).copied().unwrap_or(0),
            entrypoint: m.entrypoint,
            is_cluster: m.is_cluster,
            cluster_size,
            god: m.god,
        });
        nodes_of.insert(id.clone(), n);
    }
    for ((a, b), (kind, confidence)) in &edges {
        if !keep.contains(a) || !keep.contains(b) {
            continue;
        }
        let (Some(&na), Some(&nb)) = (nodes_of.get(a), nodes_of.get(b)) else {
            continue;
        };
        if na == nb || pet.find_edge(na, nb).is_some() {
            continue;
        }
        pet.add_edge(
            na,
            nb,
            EdgeInfo {
                kind: *kind,
                confidence: *confidence,
                dashed: filter::is_dashed(*confidence),
            },
        );
    }

    let shown_nodes = keep.len();
    BuiltGraph {
        // The default transform replaces names with "node <index>". Give the
        // graph and the custom renderer the same label at every zoom level.
        graph: egui_graphs::to_graph_custom(
            &pet,
            |node| node.set_label(node.payload().label.clone()),
            egui_graphs::default_edge_transform,
        ),
        network: std::sync::Arc::new(super::connections::Network::new(
            meta.into_iter().map(|(id, n)| {
                let source = sym_of.contains_key(id.as_str())
                    || id
                        .strip_prefix("file:")
                        .is_some_and(|p| languages.contains_key(p));
                (id, n.label, source)
            }),
            edges,
        )),
        total_nodes,
        shown_nodes,
        truncated,
    }
}

/// Leaf segment of a symbol name: `a::b::c` → `c`, `Type::method` → `method`.
fn short_label(name: &str) -> String {
    let tail = name.rsplit("::").next().unwrap_or(name);
    let tail = tail.rsplit('.').next().unwrap_or(tail);
    if tail.chars().count() > 16 {
        format!("{}…", tail.chars().take(15).collect::<String>())
    } else {
        tail.to_string()
    }
}

fn basename(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

// ── Render ──────────────────────────────────────────────────────────────────

/// The graph canvas. Rebuilds only when the graph signature changes; otherwise
/// reuses the graph already in `App::graph_state`.
pub fn ui(ui: &mut egui::Ui, app: &mut App) {
    let mut state = load_state(ui.ctx());
    let Some(idx) = app.index.clone() else {
        empty_canvas(
            ui,
            app,
            "No index yet — open a repository to build the call graph.",
        );
        return;
    };

    if let Some(id) = &app.pending_graph_focus {
        state.focus_target = Some(id.clone());
    }

    let sig = BuildSig {
        repo: idx.repo_root.clone(),
        indexed_at: idx.indexed_at.clone(),
        edges: idx.edges.len(),
        symbols: idx.symbols.len(),
        calls: app.edge_calls,
        imports: app.edge_imports,
        confidence: state.confidence,
        module: state.module.clone(),
        path: state.path.clone(),
        directory: state.directory.clone(),
        language: state.language.clone(),
        focus_target: state.focus_target.clone(),
        symbol_kind: state.symbol_kind,
        collapsed: state.collapsed.clone(),
    };
    if app.graph_state.is_none() || state.last_sig.as_ref() != Some(&sig) {
        let god: BTreeSet<String> = app
            .analysis
            .as_ref()
            .map(|a| {
                repowalk_core::metrics::god_files(&idx, a)
                    .into_iter()
                    .map(|g| g.path)
                    .collect()
            })
            .unwrap_or_default();
        let built = build_graph(
            &idx,
            &BuildParams {
                calls: app.edge_calls,
                imports: app.edge_imports,
                confidence: state.confidence,
                module: state.module.as_deref(),
                path: &state.path,
                directory: &state.directory,
                language: state.language.as_deref(),
                focus_target: state.focus_target.as_deref(),
                symbol_kind: state.symbol_kind,
                collapsed: &state.collapsed,
                god_files: &god,
                cap: NODE_CAP,
            },
        );
        state.last_sig = Some(sig);
        state.explorer.network = built.network;
        state.total_nodes = built.total_nodes;
        state.shown_nodes = built.shown_nodes;
        state.truncated = built.truncated;
        let mut graph = built.graph;
        // egui_graphs leaves every node at (0,0). The force layout can never
        // separate coincident nodes (the repulsion direction is zero), so the
        // whole graph drew as one dot with every label stacked on it. Give the
        // simulation a deterministic, non-degenerate start.
        seed_positions(&mut graph);
        app.graph_state = Some((
            (
                idx.edges.len(),
                idx.symbols.len(),
                app.edge_calls,
                app.edge_imports,
            ),
            graph,
        ));
        // Fresh graph, fresh positions: re-run (and re-fit) the chosen layout.
        arm_layout_for(ui, state.layout);
        save_state(ui.ctx(), state.clone());
    }

    if state.layout == GraphLayout::Connections && state.total_nodes > 0 {
        super::connections::ui(ui, app, &mut state);
        save_state(ui.ctx(), state);
        return;
    }
    egui::Frame::new()
        .fill(theme::bg_base())
        .stroke(egui::Stroke::new(1.0, theme::border_subtle()))
        .show(ui, |ui| {
            if state.truncated {
                caps_banner(ui, &state);
            }
            if state.shown_nodes == 0 {
                if app.pending_graph_focus.take().is_some() {
                    app.status = "The search result is outside the current graph filters.".into();
                }
                empty_canvas_inline(ui, &state, app);
                return;
            }
            // No ScrollArea wrapper: the viewer works in one transformable
            // canvas (pan/zoom), so a scroller would double-handle wheel
            // events and clip nothing that the viewer doesn't clip itself.
            let mut toggle_cluster: Option<String> = None;
            let mut relayed_click: Option<String> = None;
            if let Some((_, g)) = app.graph_state.as_mut() {
                place_captions(
                    ui,
                    g,
                    if state.layout == GraphLayout::Layered {
                        GRAPH_ID_LAYERED
                    } else {
                        GRAPH_ID
                    },
                );
                let mut interacted = false;
                let interactions = egui_graphs::SettingsInteraction::new()
                    .with_dragging_enabled(true)
                    .with_node_clicking_enabled(true)
                    .with_node_selection_enabled(true);
                let navigations = egui_graphs::SettingsNavigation::new()
                    .with_zoom_and_pan_enabled(true)
                    // Per-frame refit by the crate would cancel user pan/zoom
                    // after every gesture; the crate still fits on the first
                    // frame, and the app keeps the settled graph framed by
                    // normalizing positions instead.
                    .with_fit_to_screen_enabled(false);
                // Stable id scope: egui_graphs keys its remembered camera by
                // the widget's auto-id. Any conditional widget above the
                // canvas used to shift that id, and the crate then re-ran its
                // first-frame fit — a one-frame jolt on every transition.
                let response = ui
                    .push_id("graph-canvas", |ui| {
                        if state.layout == GraphLayout::Layered {
                            let tree_was_pending = !egui_graphs::get_layout_state::<
                                egui_graphs::LayoutStateHierarchical,
                            >(
                                ui, Some(GRAPH_ID_LAYERED.to_string())
                            )
                            .triggered;
                            let response = egui_graphs::GraphView::<
                                egui_graphs::LayoutStateHierarchical,
                                egui_graphs::LayoutHierarchical,
                            >::new()
                            .with_id(Some(GRAPH_ID_LAYERED.to_string()))
                            .with_interactions(&interactions)
                            .with_navigations(&navigations)
                            .show(ui, g);
                            // The tree pass ran inside `show` (it lays every node out
                            // once). Pull the result into view at design scale — the
                            // same treatment the force layout gets while it runs.
                            //
                            // The canvas height also changes on the first frames (the
                            // legend grows a row once the graph exists), and the crate
                            // keeps *screen* position when the widget moves. Reframe
                            // whenever the canvas settles at a new size, otherwise the
                            // tree stays glued to the old, smaller viewport.
                            let size = response.response.rect.size();
                            if tree_was_pending
                                || (!load_nav_flags(ui).user_adjusted
                                    && framed_size(ui, GRAPH_ID_LAYERED) != Some(size))
                            {
                                if tree_was_pending {
                                    wrap_levels(g, size);
                                }
                                normalize_positions(ui, g, size, GRAPH_ID_LAYERED);
                                set_framed_size(ui, GRAPH_ID_LAYERED, size);
                            }
                            response
                        } else {
                            egui_graphs::GraphView::<
                                egui_graphs::FruchtermanReingoldState,
                                egui_graphs::LayoutForceDirected<egui_graphs::FruchtermanReingold>,
                            >::new()
                            .with_id(Some(GRAPH_ID.to_string()))
                            .with_interactions(&interactions)
                            .with_navigations(&navigations)
                            .show(ui, g)
                        }
                    })
                    .inner;
                for change in &response.changes {
                    if let egui_graphs::GraphChange::NodeClicked { node } = change {
                        if let Some(n) = g.node(*node) {
                            if n.payload().is_cluster {
                                toggle_cluster = Some(n.payload().module.clone());
                            } else {
                                // Relay GENUINE click events to the
                                // interaction layer (`handle` runs one
                                // frame ahead of the widget). The crate's
                                // persistent node selection used to be
                                // the input, which re-fired every frame
                                // and broke the A→B trace picker.
                                relayed_click = Some(n.payload().id.clone());
                            }
                        }
                    }
                }

                // `Panned`/`Zoomed` are NOT proof of a user gesture: on the
                // very first frame egui_graphs fits the graph itself and
                // reports that fit as a pan/zoom change. Treating it as user
                // input set `user_adjusted` before the layout had even placed
                // the nodes, so the auto-fit below never ran and the view
                // stayed pinned at the crate's (absurd) first-frame zoom —
                // the graph showed as one giant arc instead of the graph.
                // Only real pointer input counts.
                let pointer_gesture = response.response.dragged()
                    || (response.response.hovered()
                        && ui.input(|i| {
                            i.zoom_delta() != 1.0 || i.smooth_scroll_delta() != egui::Vec2::ZERO
                        }));
                if pointer_gesture {
                    interacted = true;
                }

                // While the force layout is still breathing, keep the whole
                // graph fitted (unless the user took manual control), and
                // freeze the simulation once it settles so dragged nodes stay
                // exactly where the user put them.
                let mut flags = load_nav_flags(ui);
                let focusing = app
                    .pending_graph_focus
                    .as_ref()
                    .is_some_and(|id| g.g().node_weights().any(|node| node.payload().id == *id));
                if (interacted || focusing) && !flags.user_adjusted {
                    flags.user_adjusted = true;
                    save_nav_flags(ui, flags.clone());
                }
                let settle = egui_graphs::get_layout_state::<egui_graphs::FruchtermanReingoldState>(
                    ui,
                    Some(GRAPH_ID.to_string()),
                );
                if state.layout == GraphLayout::Force {
                    let size = response.response.rect.size();
                    // Keep the *positions* canvassed while it runs, and
                    // reframe once more if the canvas settles at a new size
                    // after the freeze.
                    let refit = !flags.user_adjusted
                        && (settle.is_running || framed_size(ui, GRAPH_ID) != Some(size));
                    if refit {
                        normalize_positions(ui, g, size, GRAPH_ID);
                        set_framed_size(ui, GRAPH_ID, size);
                    }
                    if settle.is_running
                        && (focusing
                            || layout_should_freeze(
                                settle.step_count,
                                settle.last_avg_displacement,
                            ))
                    {
                        let mut st = settle;
                        st.is_running = false;
                        egui_graphs::set_layout_state::<egui_graphs::FruchtermanReingoldState>(
                            ui,
                            st,
                            Some(GRAPH_ID.to_string()),
                        );
                    }
                }

                // U3: search → graph. Jump the camera to the requested node,
                // then draw a one-shot ring while it settles. Units are
                // widget-local: egui_graphs adds the widget origin when it
                // paints, so both pan and the pulse share it.
                let pulse_id = pulse_key();
                let now = ui.input(|input| input.time);
                let viewport = response.response.rect;
                let canvas = viewport.intersect(ui.clip_rect());
                let origin = viewport.min.to_vec2();
                let graph_id = match state.layout {
                    GraphLayout::Connections | GraphLayout::Force => GRAPH_ID,
                    GraphLayout::Layered => GRAPH_ID_LAYERED,
                };
                // A sidebar click can switch Code to Graph after the toolbar
                // was laid out. Settle the new lens row before consuming focus.
                if focusing && ui.ctx().current_pass_index() == 0 {
                    ui.ctx()
                        .request_discard("measure the graph after the toolbar changes");
                    if ui.ctx().will_discard() {
                        return;
                    }
                }
                if let Some(target) = app.pending_graph_focus.clone() {
                    let node = g
                        .g()
                        .node_indices()
                        .find(|&index| g.g()[index].payload().id == target);
                    match node.and_then(|index| g.node(index)) {
                        Some(node) => {
                            let key = node.payload().id.clone();
                            let mut meta =
                                egui_graphs::MetadataFrame::new(Some(graph_id.to_string()))
                                    .load(ui);
                            meta.pan = canvas.center().to_vec2()
                                - origin
                                - node.location().to_vec2() * meta.zoom;
                            meta.save(ui);
                            flags.user_adjusted = true;
                            save_nav_flags(ui, flags);
                            if !crate::theme::reduced_motion() {
                                ui.data_mut(|data| {
                                    data.insert_temp(pulse_id, (key, state.layout, now))
                                });
                            }
                            ui.ctx().request_repaint();
                        }
                        None => {
                            app.status =
                                "The search result is outside the current graph filters.".into();
                        }
                    }
                    app.pending_graph_focus = None;
                } else if let Some((id, layout, start)) =
                    ui.data(|data| data.get_temp::<(String, GraphLayout, f64)>(pulse_id))
                {
                    let progress = ((now - start) / PULSE_SECONDS) as f32;
                    let node = g.g().node_weights().find(|node| {
                        !crate::theme::reduced_motion()
                            && node.payload().id == id
                            && layout == state.layout
                            && progress < 1.0
                    });
                    if let Some(node) = node {
                        let meta =
                            egui_graphs::MetadataFrame::new(Some(graph_id.to_string())).load(ui);
                        ui.painter().with_clip_rect(canvas).circle_stroke(
                            meta.canvas_to_screen_pos(node.location()) + origin,
                            meta.canvas_to_screen_size(node.display().radius)
                                + 5.0
                                + 17.0 * progress,
                            egui::Stroke::new(
                                2.0,
                                theme::text_primary().gamma_multiply(1.0 - progress),
                            ),
                        );
                        ui.ctx().request_repaint();
                    } else {
                        ui.data_mut(|data| data.remove::<(String, GraphLayout, f64)>(pulse_id));
                    }
                }
            }
            // Keep the focus pulse animating until it fades out.
            if pulse_active(ui.ctx()) {
                ui.ctx().request_repaint();
            }
            // Cluster clicks navigate in Layered and expand in Force.
            // Other node clicks go through interaction::handle.
            if let Some(module) = toggle_cluster {
                let mut st = load_state(ui.ctx());
                if st.layout == GraphLayout::Layered && module != "(root)" {
                    st.directory = module;
                    st.focus_target = None;
                } else {
                    st.collapsed.remove(&module);
                }
                save_state(ui.ctx(), st);
                ui.ctx().request_repaint();
            }
            if let Some(id) = relayed_click {
                // Handed to `interaction::handle` next frame (it runs before
                // the widget, so this frame's click lands one frame later).
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::unique("graph-node-clicked"), id));
            }
        });
}

/// Honest caps banner: never silently drop nodes.
fn caps_banner(ui: &mut egui::Ui, state: &GraphUiState) {
    egui::Frame::new()
        .fill(theme::with_alpha(theme::warning(), 22))
        .inner_margin(egui::Margin::symmetric(
            theme::space_3() as i8,
            theme::space_1() as i8,
        ))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!(
                    "showing {} of {} nodes · cap {}",
                    state.shown_nodes, state.total_nodes, NODE_CAP
                ))
                .size(theme::FONT_SMALL)
                .color(theme::warning()),
            );
        });
}

/// Empty frame for "no index yet": say why it's empty AND offer the way out
/// (browsing a folder used to exist only in Text mode — opening a repo now
/// works from Graph mode too, browser button included).
fn empty_canvas(ui: &mut egui::Ui, app: &mut App, msg: &str) {
    egui::Frame::new()
        .fill(theme::bg_base())
        .stroke(egui::Stroke::new(1.0, theme::border_subtle()))
        .show(ui, |ui| {
            ui.add_space(theme::space_8());
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(msg)
                        .size(theme::FONT_BODY)
                        .color(theme::text_secondary()),
                );
                ui.add_space(theme::space_3());
                if ui
                    .button("Browse… — pick a codebase folder")
                    .on_hover_text("open the OS directory picker; the graph builds when it lands")
                    .clicked()
                {
                    app.browse_folder();
                }
            });
        });
}

/// Empty-filter state drawn inside the canvas frame (not a blank surface).
fn empty_canvas_inline(ui: &mut egui::Ui, state: &GraphUiState, app: &App) {
    let filtered = state.module.is_some()
        || !state.directory.is_empty()
        || !state.path.trim().is_empty()
        || state.language.is_some()
        || state.symbol_kind.is_some()
        || state.confidence == ConfidenceFilter::ExactOnly
        || !app.edge_calls
        || !app.edge_imports;
    let (head, sub) = if filtered {
        (
            "No nodes match the current filters.",
            "Try a parent folder or loosen the filters above.",
        )
    } else {
        (
            "No resolved call/import edges to draw for this index.",
            "The index has symbols but no resolved edges (all edges may be unresolved).",
        )
    };
    ui.add_space(theme::space_6());
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(head)
                .size(theme::FONT_BODY)
                .color(theme::text_secondary()),
        );
        ui.label(
            egui::RichText::new(sub)
                .size(theme::FONT_SMALL)
                .color(theme::text_muted()),
        );
    });
}

/// Compact toggle styled for the legend strip: muted when off, accent wash +
/// ACCENT text when on (theme `selection` tokens drive the selected state).
fn legend_toggle(ui: &mut egui::Ui, on: &mut bool, label: &str) {
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.visuals.override_text_color = Some(theme::text_muted());
        style.visuals.selection.bg_fill = theme::accent_subtle(40);
        style.visuals.selection.stroke = egui::Stroke::new(1.0, theme::accent());
        let w = &mut style.visuals.widgets;
        w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_stroke = egui::Stroke::new(1.0, theme::border_subtle());
        w.hovered.weak_bg_fill = theme::surface_hover();
        w.hovered.bg_fill = theme::surface_hover();
        w.hovered.bg_stroke = egui::Stroke::new(1.0, theme::border_strong());
        ui.toggle_value(on, egui::RichText::new(label).size(theme::FONT_SMALL));
    });
}

fn hint(text: &str) -> egui::RichText {
    egui::RichText::new(text)
        .size(theme::FONT_SMALL)
        .color(theme::text_muted())
}

fn directory_navigation(ui: &mut egui::Ui, idx: &Index, state: &mut GraphUiState) {
    {
        let mut picked = None;
        ui.menu_button("Browse folders", |ui| {
            let children: BTreeSet<_> = idx
                .files
                .iter()
                .filter_map(|file| {
                    let remainder = if state.directory.is_empty() {
                        file.path.as_str()
                    } else {
                        file.path
                            .strip_prefix(&state.directory)?
                            .strip_prefix('/')?
                    };
                    remainder.split_once('/').map(|(child, _)| child)
                })
                .collect();
            if children.is_empty() {
                ui.weak("No subfolders");
            }
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    for child in children {
                        if ui.button(child).clicked() {
                            picked = Some(if state.directory.is_empty() {
                                child.to_owned()
                            } else {
                                format!("{}/{child}", state.directory)
                            });
                            ui.close();
                        }
                    }
                });
        });
        if let Some(directory) = picked.filter(|path| *path != state.directory) {
            state.directory = directory;
            state.focus_target = None;
        }
    }
}

/// Legend / filter strip (plan §3.2 pick 3): module swatches, encoding hints,
/// edge toggles, filters (confidence / module / search), cluster controls, and
/// the trace entry point. Fixed above the canvas; never scrolls with the graph.
pub fn legend(ui: &mut egui::Ui, app: &mut App) {
    let mut state = load_state(ui.ctx());
    if state
        .last_sig
        .as_ref()
        .zip(app.index.as_ref())
        .is_some_and(|(sig, idx)| sig.repo != idx.repo_root)
    {
        state = GraphUiState {
            layout: state.layout,
            ..Default::default()
        };
    }
    let response = egui::Frame::new()
        .fill(theme::surface_e0())
        .inner_margin(egui::Margin::symmetric(
            theme::space_3() as i8,
            theme::space_2() as i8,
        ))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(state.layout == GraphLayout::Connections, "Connections")
                    .clicked()
                    && state.layout != GraphLayout::Connections
                {
                    state.layout = GraphLayout::Connections;
                    if let Some(id) = app
                        .selection
                        .as_ref()
                        .map(|s| match s {
                            crate::app::Selection::File(p) => format!("file:{p}"),
                            crate::app::Selection::Symbol(s) => s.clone(),
                        })
                        .filter(|id| state.explorer.network.find(id).is_some())
                    {
                        app.pending_graph_focus = Some(id);
                    }
                }
                let mut force = state.layout == GraphLayout::Force;
                let mut layered = state.layout == GraphLayout::Layered;
                ui.toggle_value(&mut force, "Force");
                ui.toggle_value(&mut layered, "Layered");
                if let Some(layout) = filter::resolve_layout_pick(state.layout, force, layered) {
                    if state.layout == GraphLayout::Connections {
                        if let Some(id) = state.explorer.focus().filter(|id| match &app.selection {
                            Some(crate::app::Selection::Symbol(s)) => s == id,
                            Some(crate::app::Selection::File(path)) => {
                                id.strip_prefix("file:") == Some(path.as_str())
                            }
                            None => false,
                        }) {
                            app.pending_graph_focus = Some(id);
                        }
                    }
                    state.layout = layout;
                    arm_layout_for(ui, layout);
                }
                if state.layout != GraphLayout::Connections
                    && ui
                        .button("relayout")
                        .on_hover_text("Restart the layout and fit the view")
                        .clicked()
                {
                    arm_layout_for(ui, state.layout);
                }
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut state.search)
                        .hint_text("Find a node…")
                        .desired_width(142.),
                );
                if !state.search.is_empty()
                    && ui.button("×").on_hover_text("Clear search").clicked()
                {
                    state.search.clear();
                }
                if ui.button("trace A to B").clicked() {
                    if matches!(app.trace_pick, TracePick::None) {
                        app.trace_pick = TracePick::PickA;
                    } else {
                        app.trace_pick = TracePick::None;
                    }
                    app.pending_trace_a = None;
                }
            });
            ui.horizontal_wrapped(|ui| {
                legend_toggle(ui, &mut app.edge_calls, "Calls");
                legend_toggle(ui, &mut app.edge_imports, "Imports");
                let mut exact_only = state.confidence == ConfidenceFilter::ExactOnly;
                legend_toggle(ui, &mut exact_only, "exact only");
                if exact_only != (state.confidence == ConfidenceFilter::ExactOnly) {
                    state.confidence = if exact_only {
                        ConfidenceFilter::ExactOnly
                    } else {
                        ConfidenceFilter::All
                    };
                }

                ui.separator();
                let active = [
                    state.module.is_some(),
                    !state.path.is_empty(),
                    state.symbol_kind.is_some(),
                    state.language.is_some(),
                    !state.collapsed.is_empty(),
                ]
                .into_iter()
                .filter(|x| *x)
                .count();
                ui.menu_button(
                    if active > 0 {
                        format!("Filters ({active})")
                    } else {
                        "Filters".into()
                    },
                    |ui| {
                        ui.set_width(230.);
                        ui.vertical(|ui| {
                            ui.add_space(theme::space_1());
                            ui.label(hint("module"));
                            egui::ComboBox::from_id_salt("graph-module-filter")
                                .selected_text(
                                    state.module.clone().unwrap_or_else(|| "all".to_string()),
                                )
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut state.module, None, "all modules");
                                    if let Some(idx) = app.index.clone() {
                                        let mut mods: Vec<String> = idx
                                            .files
                                            .iter()
                                            .map(|f| App::module_of(&f.path))
                                            .collect();
                                        mods.sort();
                                        mods.dedup();
                                        for m in mods {
                                            ui.selectable_value(
                                                &mut state.module,
                                                Some(m.clone()),
                                                &m,
                                            );
                                        }
                                    }
                                });

                            ui.add_space(theme::space_1());
                            ui.label(hint("path"));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.path)
                                    .hint_text("src/core")
                                    .desired_width(110.0)
                                    .font(egui::TextStyle::Small),
                            );
                            ui.label(hint("kind"));
                            egui::ComboBox::from_id_salt("graph-kind-filter")
                                .selected_text(match state.symbol_kind {
                                    None => "all".to_string(),
                                    Some(k) => format!("{k:?}"),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut state.symbol_kind, None, "all kinds");
                                    for kind in [
                                        repowalk_core::model::SymbolKind::Function,
                                        repowalk_core::model::SymbolKind::Method,
                                        repowalk_core::model::SymbolKind::Struct,
                                        repowalk_core::model::SymbolKind::Enum,
                                        repowalk_core::model::SymbolKind::Trait,
                                        repowalk_core::model::SymbolKind::Class,
                                        repowalk_core::model::SymbolKind::Mod,
                                    ] {
                                        ui.selectable_value(
                                            &mut state.symbol_kind,
                                            Some(kind),
                                            format!("{kind:?}"),
                                        );
                                    }
                                });
                            ui.label(hint("language"));
                            egui::ComboBox::from_id_salt("graph-language-filter")
                                .selected_text(state.language.as_deref().unwrap_or("all"))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut state.language, None, "all languages");
                                    if let Some(idx) = &app.index {
                                        let languages: BTreeSet<_> =
                                            idx.files.iter().map(|f| f.lang.as_str()).collect();
                                        for lang in languages {
                                            ui.selectable_value(
                                                &mut state.language,
                                                Some(lang.to_owned()),
                                                lang,
                                            );
                                        }
                                    }
                                });
                            // Collapse/expand a module into a single super-node. Clicking an
                            // on-canvas cluster expands it in Force or opens it in Layered.
                            ui.menu_button(
                                egui::RichText::new("cluster…").size(theme::FONT_SMALL),
                                |ui| {
                                    if let Some(idx) = app.index.clone() {
                                        let mut mods: Vec<String> = idx
                                            .files
                                            .iter()
                                            .map(|f| App::module_of(&f.path))
                                            .collect();
                                        mods.sort();
                                        mods.dedup();
                                        if mods.is_empty() {
                                            ui.label(hint("no modules"));
                                        }
                                        for m in mods {
                                            let mut on = state.collapsed.contains(&m);
                                            if ui.checkbox(&mut on, &m).changed() {
                                                if on {
                                                    state.collapsed.insert(m.clone());
                                                } else {
                                                    state.collapsed.remove(&m);
                                                }
                                            }
                                        }
                                    }
                                },
                            );

                            if !state.collapsed.is_empty() {
                                ui.add_space(theme::space_1());
                                if ui
                                    .button(
                                        egui::RichText::new(format!(
                                            "expand {} clusters",
                                            state.collapsed.len()
                                        ))
                                        .size(theme::FONT_SMALL),
                                    )
                                    .clicked()
                                {
                                    state.collapsed.clear();
                                }
                            }

                            if ui.button("Clear filters").clicked() {
                                state.module = None;
                                state.path.clear();
                                state.language = None;
                                state.symbol_kind = None;
                                state.collapsed.clear();
                                state.confidence = ConfidenceFilter::All;
                                ui.close();
                            }
                        });
                    },
                );
                if let Some(idx) = &app.index {
                    directory_navigation(ui, idx, &mut state);
                }
                if state.layout != GraphLayout::Connections {
                    ui.menu_button("Key", |ui| {
                        ui.label("Size shows fan-in. Rings mark entry points.");
                        ui.label("Boxes group modules. Dashed links are uncertain.");
                        ui.label("Drag to pan or move a node. Ctrl + scroll to zoom.");
                        if let Some(idx) = &app.index {
                            for m in idx
                                .files
                                .iter()
                                .map(|f| App::module_of(&f.path))
                                .collect::<BTreeSet<_>>()
                            {
                                ui.colored_label(theme::module_color(&m), m);
                            }
                        }
                    });
                    if let Some((_, g)) = &app.graph_state {
                        ui.label(hint(&format!(
                            "{} nodes · {} links",
                            g.node_count(),
                            g.edge_count()
                        )));
                    }
                }
            });
        });
    // Hairline that separates the fixed strip from the canvas below.
    ui.painter().hline(
        response.response.rect.x_range(),
        response.response.rect.bottom(),
        egui::Stroke::new(1.0, theme::border_subtle()),
    );
    save_state(ui.ctx(), state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::model::{Edge, SymbolKind};

    fn sym(id: &str, name: &str) -> Symbol {
        let (file, line) = id.rsplit_once(':').unwrap();
        Symbol {
            id: id.into(),
            name: name.into(),
            kind: SymbolKind::Function,
            signature: format!("fn {name}()"),
            doc: String::new(),
            start_line: line.parse().unwrap(),
            end_line: 0,
            container: None,
            file: file.into(),
        }
    }

    fn ed(caller: &str, callee: &str, kind: EdgeKind, confidence: Confidence) -> Edge {
        Edge {
            caller: caller.into(),
            callee: callee.into(),
            line: 1,
            kind,
            confidence,
        }
    }

    /// alpha → beta (exact call), alpha → gamma (name-only import).
    fn idx_two_modules() -> Index {
        let mut idx = Index::new("t");
        idx.symbols.push(sym("src/a.rs:1", "alpha"));
        idx.symbols.push(sym("src/a.rs:5", "beta"));
        idx.symbols.push(sym("src/b.rs:1", "gamma"));
        idx.edges.push(ed(
            "src/a.rs:1",
            "src/a.rs:5",
            EdgeKind::Call,
            Confidence::Exact,
        ));
        idx.edges.push(ed(
            "src/a.rs:1",
            "src/b.rs:1",
            EdgeKind::Import,
            Confidence::NameOnly,
        ));
        idx
    }

    fn params<'a>(collapsed: &'a BTreeSet<String>) -> BuildParams<'a> {
        BuildParams {
            calls: true,
            imports: true,
            confidence: ConfidenceFilter::All,
            module: None,
            path: "",
            directory: "",
            language: None,
            focus_target: None,
            symbol_kind: None,
            collapsed,
            god_files: &EMPTY_GOD,
            cap: NODE_CAP,
        }
    }

    // A function-local `&'static` empty set keeps `params` borrow-clean.
    static EMPTY_GOD: BTreeSet<String> = BTreeSet::new();

    #[test]
    fn directory_focus_intersects_manual_filters_and_expands_its_cluster() {
        use repowalk_core::model::FileEntry;
        let mut idx = Index::new("/demo");
        for (id, name, lang) in [
            ("src/auth/a.rs:1", "a", "rust"),
            ("src/auth/b.rs:1", "b", "rust"),
            ("src/auth/token/c.py:1", "c", "py"),
            ("src/other/d.rs:1", "d", "rust"),
        ] {
            let symbol = sym(id, name);
            idx.files.push(FileEntry {
                path: symbol.file.clone(),
                lang: lang.into(),
                lines: 1,
                mtime: 0,
                is_entrypoint: false,
            });
            idx.symbols.push(symbol);
        }
        for id in [
            "src/auth/b.rs:1",
            "src/auth/token/c.py:1",
            "src/other/d.rs:1",
        ] {
            idx.edges
                .push(ed("src/auth/a.rs:1", id, EdgeKind::Call, Confidence::Exact));
        }

        let collapsed = BTreeSet::from(["src/auth".to_owned()]);
        let mut p = params(&collapsed);
        let overview = build_graph(&idx, &p);
        assert!(overview
            .graph
            .g()
            .node_weights()
            .any(|n| n.payload().id == "cluster:src/auth"));

        p.directory = "src/auth";
        p.path = "src";
        p.language = Some("rust");
        let focused = build_graph(&idx, &p);
        let ids: Vec<_> = focused
            .graph
            .g()
            .node_weights()
            .map(|n| n.payload().id.as_str())
            .collect();
        assert_eq!(ids, ["src/auth/a.rs:1", "src/auth/b.rs:1"]);
        assert_eq!(focused.graph.edge_count(), 1);

        p.calls = false;
        assert_eq!(build_graph(&idx, &p).shown_nodes, 0);
        p.calls = true;
        p.path = "src/other";
        assert_eq!(build_graph(&idx, &p).shown_nodes, 0);
    }

    #[test]
    fn explicit_search_target_survives_clustering_and_the_cap() {
        let mut idx = Index::new("/demo");
        idx.symbols.push(sym("src/a.rs:1", "a"));
        idx.symbols.push(sym("src/b.rs:1", "b"));
        idx.edges.push(ed(
            "src/a.rs:1",
            "src/b.rs:1",
            EdgeKind::Call,
            Confidence::Exact,
        ));

        let mut p = params(&EMPTY_GOD);
        p.focus_target = Some("src/a.rs:1");
        p.cap = 1;
        let graph = build_graph(&idx, &p);
        assert!(graph.truncated);
        assert_eq!(
            graph.graph.g().node_weights().next().unwrap().payload().id,
            "src/a.rs:1"
        );

        let collapsed = BTreeSet::from(["src".to_owned()]);
        p.collapsed = &collapsed;
        p.cap = 2;
        let graph = build_graph(&idx, &p);
        assert!(graph
            .graph
            .g()
            .node_weights()
            .any(|n| n.payload().id == "src/a.rs:1"));
        assert!(graph
            .graph
            .g()
            .node_weights()
            .any(|n| n.payload().id == "cluster:src"));
        assert_eq!(graph.graph.edge_count(), 1);
    }

    #[test]
    fn path_and_kind_filters_drop_edges_outside_the_selection() {
        let mut idx = Index::new("/repo");
        idx.symbols.push(sym_kind(
            "src/core/a.rs:1",
            "parse",
            repowalk_core::model::SymbolKind::Function,
        ));
        idx.symbols.push(sym_kind(
            "src/core/a.rs:12",
            "emit",
            repowalk_core::model::SymbolKind::Function,
        ));
        idx.symbols.push(sym_kind(
            "src/core/a.rs:20",
            "Node",
            repowalk_core::model::SymbolKind::Struct,
        ));
        idx.symbols.push(sym_kind(
            "src/cli/main.rs:1",
            "main",
            repowalk_core::model::SymbolKind::Function,
        ));
        for s in &mut idx.symbols {
            s.end_line = s.start_line + 6;
        }
        let mut inside = ed(
            "parse",
            "src/core/a.rs:12",
            EdgeKind::Call,
            Confidence::Exact,
        );
        inside.line = 2;
        let mut to_struct = ed(
            "parse",
            "src/core/a.rs:20",
            EdgeKind::Call,
            Confidence::Exact,
        );
        to_struct.line = 3;
        let mut from_cli = ed("main", "src/core/a.rs:1", EdgeKind::Call, Confidence::Exact);
        from_cli.line = 2;
        idx.edges.extend([inside, to_struct, from_cli]);

        let collapsed = BTreeSet::new();
        let mut p = params(&collapsed);
        p.path = "src/core";
        let labels = labels_of(&build_graph(&idx, &p));
        assert!(labels.iter().any(|l| l == "parse"), "{labels:?}");
        assert!(labels.iter().any(|l| l == "emit"), "{labels:?}");
        assert!(
            labels.iter().all(|l| l != "main"),
            "cli/main is outside src/core: {labels:?}"
        );

        p.symbol_kind = Some(repowalk_core::model::SymbolKind::Function);
        let labels = labels_of(&build_graph(&idx, &p));
        assert!(labels.iter().any(|l| l == "parse"), "{labels:?}");
        assert!(
            labels.iter().all(|l| l != "Node"),
            "struct Node is not a function: {labels:?}"
        );
    }

    fn labels_of(built: &BuiltGraph) -> Vec<String> {
        built
            .graph
            .g()
            .node_weights()
            .map(|n| n.payload().label.clone())
            .collect()
    }

    fn sym_kind(id: &str, name: &str, kind: repowalk_core::model::SymbolKind) -> Symbol {
        let mut s = sym(id, name);
        s.kind = kind;
        s.file = id.rsplit_once(':').unwrap().0.to_string();
        s.start_line = id.rsplit_once(':').unwrap().1.parse().unwrap();
        s.end_line = s.start_line;
        s
    }

    #[test]
    fn labels_are_real_names_and_non_exact_edges_are_dashed() {
        let idx = idx_two_modules();
        let collapsed = BTreeSet::new();
        let built = build_graph(&idx, &params(&collapsed));

        let mut labels: Vec<String> = built
            .graph
            .g()
            .node_weights()
            .map(|n| n.payload().label.clone())
            .collect();
        labels.sort();
        assert_eq!(
            labels,
            vec!["alpha", "beta", "gamma"],
            "real names, not ids"
        );
        // Ids must never be used as labels.
        assert!(built
            .graph
            .g()
            .node_weights()
            .all(|n| !n.payload().label.contains("src/")));

        let dashed: Vec<EdgeKind> = built
            .graph
            .g()
            .edge_weights()
            .filter(|e| e.payload().dashed)
            .map(|e| e.payload().kind)
            .collect();
        assert_eq!(
            dashed,
            vec![EdgeKind::Import],
            "only the NameOnly edge dashes"
        );
        assert_eq!(built.shown_nodes, 3);
        assert!(!built.truncated);
    }

    #[test]
    fn clustering_is_deterministic_and_collapses_only_listed_modules() {
        let idx = idx_two_modules();
        let mut collapsed = BTreeSet::new();
        collapsed.insert("src".to_string());
        let a = build_graph(&idx, &params(&collapsed));
        let b = build_graph(&idx, &params(&collapsed));

        // src has alpha+beta+gamma as distinct members → one super-node.
        let ids_a: Vec<(String, usize)> = a
            .graph
            .g()
            .node_weights()
            .map(|n| (n.payload().id.clone(), n.payload().cluster_size))
            .collect();
        let ids_b: Vec<(String, usize)> = b
            .graph
            .g()
            .node_weights()
            .map(|n| (n.payload().id.clone(), n.payload().cluster_size))
            .collect();
        assert_eq!(ids_a, ids_b, "cluster assignment is deterministic");
        assert_eq!(ids_a, vec![("cluster:src".to_string(), 3)]);
        let node = a.graph.g().node_weights().next().unwrap();
        assert!(node.payload().is_cluster);
        assert_eq!(
            node.payload().label,
            "src",
            "cluster shows the real module name"
        );

        // A non-collapsed module keeps its individual nodes.
        let open = BTreeSet::new();
        let c = build_graph(&idx, &params(&open));
        assert!(c.graph.g().node_weights().all(|n| !n.payload().is_cluster));
    }

    #[test]
    fn empty_and_filtered_states_do_not_panic_and_report_zero() {
        // Empty index.
        let empty = Index::new("t");
        let collapsed = BTreeSet::new();
        let built = build_graph(&empty, &params(&collapsed));
        assert_eq!(built.shown_nodes, 0);
        assert_eq!(built.total_nodes, 0);

        // Module filter that matches nothing → empty graph, no panic.
        let idx = idx_two_modules();
        let mut p = params(&collapsed);
        p.module = Some("nope");
        let filtered = build_graph(&idx, &p);
        assert_eq!(filtered.shown_nodes, 0);
        assert_eq!(filtered.graph.g().node_count(), 0);

        // Exact-only drops the NameOnly import (still keeps exact call nodes).
        let mut p2 = params(&collapsed);
        p2.confidence = ConfidenceFilter::ExactOnly;
        let exact = build_graph(&idx, &p2);
        assert!(exact.graph.g().edge_weights().all(|e| !e.payload().dashed));
    }

    #[test]
    fn cap_truncates_deterministically_and_is_reported() {
        let idx = idx_two_modules();
        let collapsed = BTreeSet::new();
        let mut p = params(&collapsed);
        p.cap = 1;
        let a = build_graph(&idx, &p);
        let b = build_graph(&idx, &p);
        assert!(a.truncated && b.truncated, "cap must be reported");
        assert_eq!(a.total_nodes, 3);
        assert_eq!(a.shown_nodes, 1);
        assert!(a.network.find("src/a.rs:1").is_some());
        assert!(a.network.find("src/b.rs:1").is_some());
        let id_a: Vec<String> = a
            .graph
            .g()
            .node_weights()
            .map(|n| n.payload().id.clone())
            .collect();
        let id_b: Vec<String> = b
            .graph
            .g()
            .node_weights()
            .map(|n| n.payload().id.clone())
            .collect();
        assert_eq!(id_a, id_b, "cap keeps a deterministic top-fan-in slice");
        // alpha has fan-in 0; beta and gamma each 1 → kept node is a callee.
        assert_eq!(id_a.len(), 1);
    }

    #[test]
    fn full_zoom_keeps_indexed_names_after_renderer_updates() {
        let idx = idx_two_modules();
        for collapsed in [BTreeSet::new(), BTreeSet::from(["src".to_owned()])] {
            let built = build_graph(&idx, &params(&collapsed));
            assert!(built.shown_nodes > 0);
            for n in built.graph.g().node_weights() {
                let mut shape = n.display().clone();
                assert_eq!(n.label(), n.payload().label);
                assert_eq!(shape.label, n.payload().label);
                shape.update(n.props());
                assert_eq!(shape.label, n.payload().label);
                assert!(!shape.label.starts_with("node "));
            }
        }
    }

    #[test]
    fn layered_forest_wraps_and_keeps_each_node_distinct() {
        let idx = idx_two_modules();
        let mut graph = build_graph(&idx, &params(&BTreeSet::new())).graph;
        for n in graph.g_mut().node_weights_mut() {
            n.set_location(egui::Pos2::ZERO);
        }
        wrap_levels(&mut graph, egui::vec2(640., 480.));
        let positions = graph
            .g()
            .node_weights()
            .map(|n| (n.location().x as i32, n.location().y as i32))
            .collect::<BTreeSet<_>>();
        assert_eq!(positions.len(), 3);
        assert!(positions.iter().any(|(_, y)| *y > 0));
    }

    #[test]
    fn force_layout_starts_from_distinct_positions() {
        let idx = idx_two_modules();
        let collapsed = BTreeSet::new();
        let built = build_graph(&idx, &params(&collapsed));
        let mut graph = built.graph;
        // egui_graphs leaves every node at (0,0); unseeded, the force layout
        // can never separate them and the whole graph renders as one dot.
        assert!(graph
            .g()
            .node_weights()
            .all(|n| n.location() == egui::Pos2::ZERO));
        seed_positions(&mut graph);
        let pos: Vec<egui::Pos2> = graph.g().node_weights().map(|n| n.location()).collect();
        assert!(pos.len() >= 3);
        for (i, a) in pos.iter().enumerate() {
            for b in &pos[i + 1..] {
                assert!(
                    (*a - *b).length() > 1.0,
                    "seeded positions must differ: {a:?} vs {b:?}"
                );
            }
        }
    }

    #[test]
    fn short_label_is_the_leaf_segment() {
        assert_eq!(short_label("foo::bar::baz"), "baz");
        assert_eq!(short_label("Type::method"), "method");
        assert_eq!(short_label("plain"), "plain");
        assert_eq!(basename("src/graph/render.rs"), "render.rs");
    }

    #[test]
    fn freeze_only_after_settling_or_cap() {
        // Too few steps: never frozen, even at zero displacement.
        assert!(!layout_should_freeze(
            LAYOUT_SETTLE_MIN_STEPS - 1,
            Some(0.0)
        ));
        // Settled: enough steps + tiny average displacement.
        assert!(layout_should_freeze(
            LAYOUT_SETTLE_MIN_STEPS,
            Some(LAYOUT_SETTLE_AVG * 0.9)
        ));
        // Still breathing: displacement above the settle threshold.
        assert!(!layout_should_freeze(
            LAYOUT_SETTLE_MIN_STEPS + 10,
            Some(LAYOUT_SETTLE_AVG * 3.0)
        ));
        // No measurement yet (never froze on missing data).
        assert!(!layout_should_freeze(LAYOUT_SETTLE_MIN_STEPS + 10, None));
        // Hard cap freezes regardless of displacement.
        assert!(layout_should_freeze(LAYOUT_STEPS_CAP, Some(100.0)));
        assert!(layout_should_freeze(LAYOUT_STEPS_CAP, None));
    }

    #[test]
    fn fit_pan_zoom_matches_metadata_semantics_and_rejects_junk() {
        use eframe::egui::{pos2, vec2};
        let bounds = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 50.0));
        let canvas = vec2(200.0, 125.0);
        let (zoom, pan) = fit_pan_zoom(bounds, canvas, 0.0).unwrap();
        // Height is the binding axis: 125 / 50 = 2.5; width allows 2.0.
        assert_eq!(zoom, 2.0);
        // screen = pan + canvas·zoom maps the bounds center to canvas center.
        let screen_center = pan + bounds.center().to_vec2() * zoom;
        assert!((screen_center - canvas * 0.5).length() < 1e-4);
        // Padding widens the margins (smaller zoom, same centered result).
        let (z2, p2) = fit_pan_zoom(bounds, canvas, 0.1).unwrap();
        assert!(z2 < zoom);
        let screen2 = p2 + bounds.center().to_vec2() * z2;
        assert!((screen2 - canvas * 0.5).length() < 1e-4);
        // Degenerate input: no wild zoom.
        assert!(fit_pan_zoom(egui::Rect::NOTHING, canvas, 0.1).is_none());
        assert!(fit_pan_zoom(bounds, vec2(0.0, 125.0), 0.1).is_none());
        assert!(fit_pan_zoom(
            egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(f32::NAN, 3.0)),
            canvas,
            0.1
        )
        .is_none());
    }

    #[test]
    fn framing_keeps_labels_inside_the_canvas() {
        use eframe::egui::vec2;
        let span = vec2(494.0, 336.0);
        let extra_min = vec2(26.0, 26.0);
        // Labels hang below a node, so the bottom allowance is taller.
        let extra_max = vec2(26.0, 60.0);
        let canvas = vec2(642.0, 392.0);
        let (scale, offset) = frame_positions(span, extra_min, extra_max, canvas).unwrap();
        assert!(scale.is_finite() && scale > 0.0);
        let min = offset - span * 0.5 * scale - extra_min;
        let max = offset + span * 0.5 * scale + extra_max;
        assert!(min.x >= 0.0 && min.y >= 0.0, "{min:?} escapes the canvas");
        assert!(
            max.x <= canvas.x && max.y <= canvas.y,
            "{max:?} escapes the canvas"
        );
        // Centered on the node bounds, label strip included.
        let mid = (min + max) * 0.5;
        assert!(
            (mid - canvas * 0.5).length() < 1e-3,
            "{mid:?} is off-center"
        );
    }

    #[test]
    fn framing_a_single_node_keeps_design_scale_and_centers_it() {
        use eframe::egui::vec2;
        let (scale, offset) = frame_positions(
            vec2(0.0, 0.0),
            vec2(5.0, 5.0),
            vec2(5.0, 39.0),
            vec2(300.0, 200.0),
        )
        .unwrap();
        assert_eq!(scale, 1.0);
        // Canvas center, shifted up by half the asymmetric label allowance.
        assert!((offset - vec2(150.0, 83.0)).length() < 1e-3, "{offset:?}");
        // Degenerate canvas: no wild transform.
        assert!(frame_positions(
            vec2(1.0, 1.0),
            vec2(1.0, 1.0),
            vec2(1.0, 1.0),
            vec2(0.0, 0.0)
        )
        .is_none());
    }

    /// Spot-check against a real learned index: every visible node label is a
    /// real name (symbol name / file path), never a `path:line` id.
    #[test]
    fn learned_index_labels_are_real_names() {
        let root = std::env::temp_dir().join(format!("rw-graph-label-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/main.rs"),
            "fn main() {\n    helper();\n}\n\nfn helper() {}\n",
        )
        .unwrap();

        let (idx, _analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
        let collapsed = BTreeSet::new();
        let built = build_graph(&idx, &params(&collapsed));
        assert!(
            built.graph.g().edge_count() >= 1,
            "expected main→helper to resolve"
        );
        for node in built.graph.g().node_weights() {
            let p = node.payload();
            if p.id.starts_with("file:") {
                assert!(!p.label.is_empty());
            } else {
                assert!(
                    !p.label.contains(':'),
                    "node label {:?} looks like an id, not a real name",
                    p.label
                );
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
