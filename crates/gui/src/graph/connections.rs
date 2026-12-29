//! Indexed, deterministic one-hop exploration. Use the filtered edge set before
//! overview sampling, so a leaf outside the drawing budget is still reachable.
use super::filter::{self, GraphUiState};
use crate::{
    app::{App, Selection, TracePick},
    theme,
};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Stroke};
use repowalk_core::model::{Confidence, EdgeKind};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default, Debug, Clone)]
pub struct Explorer {
    pub network: Arc<Network>,
    current: Option<String>,
    history: Vec<String>,
    pages: [usize; 2],
}

#[derive(Debug)]
struct Link {
    peer: usize,
    kind: EdgeKind,
    confidence: Confidence,
}

#[derive(Default, Debug)]
struct Node {
    id: String,
    label: String,
    has_source: bool,
    links: [Vec<Link>; 2],
}

#[derive(Default, Debug)]
pub struct Network {
    nodes: Vec<Node>,
    hub: usize,
}

impl Network {
    pub fn new(
        labels: impl Iterator<Item = (String, String, bool)>,
        edges: BTreeMap<(String, String), (EdgeKind, Confidence)>,
    ) -> Self {
        let mut nodes: Vec<_> = labels
            .map(|(id, label, has_source)| Node {
                has_source,
                id,
                label,
                ..Default::default()
            })
            .collect();
        nodes.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        let mut net = Self { nodes, hub: 0 };
        for ((a, b), (kind, confidence)) in edges {
            if let (Some(from), Some(to)) = (net.find(&a), net.find(&b)) {
                net.nodes[from].links[1].push(Link {
                    peer: to,
                    kind,
                    confidence,
                });
                net.nodes[to].links[0].push(Link {
                    peer: from,
                    kind,
                    confidence,
                });
            }
        }
        // Prefer a two-sided starting point. Resolve all ties by stable source id.
        net.hub = net
            .nodes
            .iter()
            .enumerate()
            .max_by_key(|(i, n)| {
                let [a, b] = n.links.each_ref().map(Vec::len);
                (a.min(b) > 0, a + b, std::cmp::Reverse(*i))
            })
            .map_or(0, |(i, _)| i);
        net
    }

    pub(super) fn find(&self, id: &str) -> Option<usize> {
        self.nodes
            .binary_search_by(|node| node.id.as_str().cmp(id))
            .ok()
    }
}

impl Explorer {
    pub fn focus(&self) -> Option<String> {
        self.current.clone()
    }
    fn visit(&mut self, id: &str) {
        if self.current.as_deref() != Some(id) {
            if let Some(old) = self.current.replace(id.to_owned()) {
                if self.history.len() >= 64 {
                    self.history.remove(0);
                }
                self.history.push(old);
            }
            self.pages = [0; 2];
        }
    }
}

fn connector(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2, color: Color32, dashed: bool) {
    let mid = (a.x + b.x) * 0.5;
    let curve = egui::epaint::CubicBezierShape::from_points_stroke(
        [a, pos2(mid, a.y), pos2(mid, b.y), b],
        false,
        Color32::TRANSPARENT,
        Stroke::new(1.6, color),
    );
    if dashed {
        p.extend(egui::Shape::dashed_line(
            &curve.flatten(None),
            Stroke::new(1.6, color),
            5.,
            4.,
        ));
    } else {
        p.add(curve);
    }
    p.add(egui::Shape::convex_polygon(
        vec![b, b - vec2(7., 4.), b - vec2(7., -4.)],
        color,
        Stroke::NONE,
    ));
}

fn card(ui: &mut egui::Ui, r: Rect, n: &Node, link: Option<&Link>, color: Color32) -> bool {
    let focused = link.is_none();
    let resp = ui.allocate_rect(r, egui::Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    let p = ui.painter();
    let fill = if hot {
        theme::surface_hover()
    } else if focused {
        theme::surface_selected()
    } else {
        theme::surface_e1()
    };
    p.rect(
        r,
        theme::CORNER_MD,
        fill,
        Stroke::new(
            if focused || hot { 1.6 } else { 1. },
            if hot || focused {
                color
            } else {
                theme::border_strong()
            },
        ),
        egui::StrokeKind::Inside,
    );
    let left = r.left() + theme::space_3();
    let y = r.center().y;
    let tag = if let Some(l) = link {
        format!(
            "{:?}  ·  {}{:?}",
            l.kind,
            if filter::is_dashed(l.confidence) {
                "? "
            } else {
                ""
            },
            l.confidence
        )
    } else if n.id.starts_with("cluster:") {
        "Expand module".into()
    } else if !n.has_source {
        "Name only".into()
    } else {
        "Open source".into()
    };
    let clip = p.with_clip_rect(r.shrink(4.).intersect(ui.clip_rect()));
    let detail = n.id.strip_prefix("file:").unwrap_or(&n.id);
    let title = if n.id.starts_with("file:") {
        n.label.rsplit('/').next().unwrap_or(&n.label)
    } else {
        &n.label
    };
    for (dy, value, c, size) in [
        (-18., title, theme::text_primary(), theme::FONT_BODY),
        (0., detail, theme::text_secondary(), theme::FONT_SMALL),
        (18., tag.as_str(), color, theme::FONT_SMALL),
    ] {
        let mut job = egui::text::LayoutJob::simple_singleline(
            value.into(),
            egui::FontId::monospace(size),
            c,
        );
        job.wrap.max_width = r.width() - theme::space_6();
        job.wrap.max_rows = 1;
        let galley = clip.layout_job(job);
        clip.galley(pos2(left, y + dy - galley.size().y / 2.), galley, c);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &n.label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{}\n{}\n{tag}", n.label, n.id))
        .clicked()
}

fn neighborhood(
    ui: &mut egui::Ui,
    net: &Network,
    focus: usize,
    pages: &mut [usize; 2],
) -> Option<usize> {
    let mut picked = None;
    let n = &net.nodes[focus];
    let colors = [theme::info(), theme::success()];
    let wide = ui.available_width() >= 760.;
    let height = ui.available_height().max(220.);
    let count = if wide {
        (((height - 45.) / 80.) as usize).clamp(1, 12)
    } else {
        4
    };
    let gap = if wide {
        (ui.available_width() * 0.085).clamp(42., 100.)
    } else {
        0.
    };
    let width = if wide {
        (ui.available_width() - gap * 2.) / 3.
    } else {
        ui.available_width()
    };
    let origin = ui.cursor().min;
    let center = Rect::from_center_size(
        pos2(
            origin.x + ui.available_width() / 2.,
            origin.y + if wide { height * 0.5 + 18. } else { 40. },
        ),
        vec2(width, 80.),
    );
    if card(ui, center, n, None, theme::accent()) {
        picked = Some(focus);
    }
    for side in 0..2 {
        let color = colors[side];
        let links = &n.links[side];
        let title = ["Incoming", "Outgoing"][side];
        let left = if wide {
            origin.x + (side * 2) as f32 * (width + gap)
        } else {
            origin.x
        };
        let top = if wide {
            origin.y
        } else {
            ui.cursor().top() + theme::space_3()
        };
        let header = Rect::from_min_size(pos2(left, top), vec2(width, 32.));
        let total = links.len().div_ceil(count).max(1);
        let page = &mut pages[side];
        *page = (*page).min(total - 1);
        ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{title}  {}", links.len()))
                        .strong()
                        .color(color),
                );
                if total > 1 {
                    ui.spacing_mut().item_spacing.x = theme::space_1();
                    if ui
                        .small_button("‹")
                        .on_hover_text("Previous page")
                        .clicked()
                    {
                        *page = (*page + total - 1) % total;
                    }
                    ui.small(format!("{}/{total}", *page + 1));
                    if ui.button("›").on_hover_text("Next page").clicked() {
                        *page = (*page + 1) % total;
                    }
                }
            });
        });
        let visible = &links[*page * count..links.len().min((*page + 1) * count)];
        let start = if wide {
            center.center().y - visible.len() as f32 * 40.
        } else {
            top + 38.
        };
        if links.is_empty() {
            ui.painter().text(
                pos2(left + width / 2., start + 12.),
                egui::Align2::CENTER_CENTER,
                "No links in scope",
                egui::FontId::proportional(theme::FONT_BODY),
                theme::text_muted(),
            );
            if !wide {
                ui.add_space(32.);
            }
        }
        for (row, l) in visible.iter().enumerate() {
            let r =
                Rect::from_min_size(pos2(left, start + row as f32 * 80. + 4.), vec2(width, 72.));
            if wide {
                let (a, b) = if side == 0 {
                    (r.right_center(), center.left_center())
                } else {
                    (center.right_center(), r.left_center())
                };
                connector(
                    ui.painter(),
                    a,
                    b,
                    theme::with_alpha(color, 185),
                    filter::is_dashed(l.confidence),
                );
            }
            if card(ui, r, &net.nodes[l.peer], Some(l), color) {
                picked = Some(l.peer);
            }
        }
    }
    picked
}

pub fn ui(ui: &mut egui::Ui, app: &mut App, state: &mut GraphUiState) {
    let explorer = &mut state.explorer;
    let net = explorer.network.clone();
    if let Some(id) = app.pending_graph_focus.take() {
        if net.find(&id).is_some() {
            explorer.visit(&id);
            state.search.clear();
        } else {
            app.status = "The search result is outside the current graph filters.".into();
        }
    }
    let focus = explorer
        .current
        .as_deref()
        .and_then(|id| net.find(id))
        .unwrap_or(net.hub);
    let n = &net.nodes[focus];
    explorer.current = Some(n.id.clone());
    explorer.history.retain(|id| net.find(id).is_some());
    let mut picked = None;
    let searching = !state.search.trim().is_empty();
    egui::Frame::new()
        .fill(theme::bg_base())
        .stroke(Stroke::new(1., theme::border_strong()))
        .corner_radius(theme::CORNER_MD)
        .inner_margin(theme::space_3())
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(!explorer.history.is_empty(), egui::Button::new("‹ Back"))
                    .clicked()
                {
                    if let Some(id) = explorer.history.pop() {
                        picked = net.find(&id);
                        explorer.current = None;
                    }
                }
                ui.strong(format!("{} nodes", net.nodes.len()));
                ui.label(
                    egui::RichText::new("Follow a link or open the center node in source.")
                        .color(theme::text_secondary()),
                );
            });
            ui.separator();
            let scroll = egui::ScrollArea::vertical().auto_shrink([false, false]);
            if !searching {
                scroll.id_salt(("links", focus)).show(ui, |ui| {
                    picked = picked.or_else(|| neighborhood(ui, &net, focus, &mut explorer.pages));
                });
            } else {
                let query = state.search.trim().to_lowercase();
                let matches: Vec<_> = net
                    .nodes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| {
                        n.label.to_lowercase().contains(&query)
                            || n.id.to_lowercase().contains(&query)
                    })
                    .collect();
                ui.weak(format!("{} matches", matches.len()));
                let row = ui.spacing().interact_size.y;
                scroll.id_salt(("matches", query)).show_rows(
                    ui,
                    row,
                    matches.len(),
                    |ui, range| {
                        for &(index, node) in &matches[range] {
                            let label = format!("{}     ·     {}", node.label, node.id);
                            if ui
                                .add_sized(
                                    [ui.available_width(), row],
                                    egui::Button::new(&label).truncate(),
                                )
                                .on_hover_text(label)
                                .clicked()
                            {
                                picked = Some(index);
                            }
                        }
                    },
                );
            }
        });
    if let Some(index) = picked {
        let id = &net.nodes[index].id;
        state.search.clear();
        if let Some(module) = id.strip_prefix("cluster:") {
            state.collapsed.remove(module);
            explorer.current = None;
        } else if matches!(app.trace_pick, TracePick::None) && index == focus && !searching {
            if !n.has_source {
                app.status = "No unique source location for this name.".into();
                return;
            }
            app.select(id.strip_prefix("file:").map_or_else(
                || Selection::Symbol(id.clone()),
                |p| Selection::File(p.into()),
            ));
            app.set_mode(crate::app::Mode::Text);
        } else {
            if matches!(app.trace_pick, TracePick::None) {
                explorer.visit(id);
            }
            ui.data_mut(|d| d.insert_temp(egui::Id::new("graph-node-clicked"), id.clone()));
        }
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_keep_direction_evidence_and_stable_hub() {
        let net = Network::new(
            ["z", "a", "mid"]
                .into_iter()
                .map(|s| (s.into(), s.into(), true)),
            BTreeMap::from([
                (
                    ("a".into(), "mid".into()),
                    (EdgeKind::Call, Confidence::Exact),
                ),
                (
                    ("mid".into(), "z".into()),
                    (EdgeKind::Import, Confidence::Exact),
                ),
            ]),
        );
        let n = &net.nodes[net.hub];
        assert_eq!(n.id, "mid");
        assert_eq!(net.nodes[n.links[0][0].peer].id, "a");
        assert_eq!(n.links[1][0].kind, EdgeKind::Import);
        assert_eq!(net.nodes[n.links[1][0].peer].id, "z");
    }
}
