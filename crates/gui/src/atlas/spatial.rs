//! Inspector's growing dependency map. Selection changes the highlight. Only
//! newly discovered nodes receive positions, including across Back and Forward.
use super::{
    canvas::{self, Cards, Pick},
    Catalog, Filter, View,
};
use crate::theme as t;
use eframe::egui::*;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 300;
const PITCH: f32 = 206.;
const CARD: f32 = 166.;
type Slot = (i32, i32);

fn position((column, row): Slot) -> Vec2 {
    vec2(column as f32 * PITCH, row as f32 * t::MAP_ROW)
}

#[derive(Default)]
pub(super) struct Map {
    slots: BTreeMap<usize, Slot>,
    occupied: BTreeSet<Slot>,
    // Directed pair -> representative evidence and observed count.
    links: BTreeMap<(usize, usize), (usize, usize)>,
    filter: Filter,
    focus: Option<usize>,
    camera: Camera,
    limited: bool,
}

impl Map {
    // Also used when following the full Inspector list beyond the canvas preview.
    pub fn follow(&mut self, from: usize, to: usize, view: &View) {
        if self.focus != Some(from) {
            return;
        }
        for incoming in [true, false] {
            if let Some(&evidence) = view.links.get(&(incoming, to)) {
                self.link(from, to, incoming, evidence);
            }
        }
    }

    fn link(&mut self, id: usize, next: usize, incoming: bool, evidence: (usize, usize)) {
        if id == next {
            return;
        }
        if !self.slots.contains_key(&next) {
            if self.slots.len() >= LIMIT {
                self.limited = true;
                return;
            }
            let (x, y) = self.slots[&id];
            let col = if incoming { x - 1 } else { x + 1 };
            // Alternate above and below the parent, never reflow older siblings.
            let slot = (0..)
                .flat_map(|d| [(col, y + d), (col, y - d)])
                .find(|s| self.occupied.insert(*s))
                .unwrap();
            self.slots.insert(next, slot);
        }
        let pair = if incoming { (next, id) } else { (id, next) };
        self.links.insert(pair, evidence);
    }

    fn expand(&mut self, id: usize, view: &View, filter: Filter, cap: usize) {
        if self.filter != filter || !self.slots.contains_key(&id) {
            *self = Self {
                filter,
                ..Self::default()
            };
            self.slots.insert(id, (0, 0));
            self.occupied.insert((0, 0));
        }
        if self.focus == Some(id) {
            return;
        }
        self.focus = Some(id);
        for (incoming, items) in [(true, &view.incoming), (false, &view.outgoing)] {
            for &(next, _) in items.iter().take(cap) {
                self.link(id, next, incoming, view.links[&(incoming, next)]);
            }
        }
    }

    pub fn controls(&mut self, ui: &mut Ui) {
        if ui.button("−").on_hover_text("Zoom out").clicked() {
            self.camera.zoom(0.85, Vec2::ZERO);
        }
        if ui
            .button("Fit all")
            .on_hover_text("Fit every branch. Drag empty space to pan.")
            .clicked()
        {
            self.camera.fit = true;
        }
        if ui.button("+").on_hover_text("Zoom in").clicked() {
            self.camera.zoom(1. / 0.85, Vec2::ZERO);
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        c: &Catalog,
        id: usize,
        v: &View,
        filter: Filter,
        expanded: bool,
    ) -> Option<Pick> {
        let h = if expanded {
            ui.available_height().max(112.)
        } else {
            (ui.available_height() * 0.60).clamp(122., 460.)
        };
        let cap = if h >= 368. {
            5
        } else if h >= 210. {
            3
        } else {
            1
        };
        let changed = self.focus != Some(id);
        self.expand(id, v, filter, cap);
        let (frame, drag) =
            ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click_and_drag());
        let p = ui.painter_at(frame);
        p.rect_filled(frame, 10, t::bg_base());
        let bar = frame.with_max_y(frame.top() + 32.);
        // The complete canvas is already allocated. A scope that advances the
        // parent cursor here would lay the evidence rows on top of the graph.
        {
            let ui = &mut ui.new_child(
                UiBuilder::new()
                    .max_rect(bar.shrink2(vec2(8., 0.)))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            ui.set_clip_rect(ui.clip_rect().intersect(bar));
            if ui
                .small_button("Restart here")
                .on_hover_text("Clear the map and start from this selection")
                .clicked()
            {
                *self = Self::default();
                self.expand(id, v, filter, cap);
            }
            ui.weak(format!("{} nodes", self.slots.len()));
            if self.limited {
                ui.colored_label(t::warning(), "Map full");
            } else if bar.width() > 370. {
                ui.weak(if v.incoming.len() > cap || v.outgoing.len() > cap {
                    "More in Used by and Uses"
                } else {
                    "Select a node to expand"
                });
            }
        }
        let content = frame.with_min_y(bar.bottom());
        let painter = p.with_clip_rect(content);
        let colors = t::map_colors();
        let mut bounds = Rect::NOTHING;
        for &slot in self.slots.values() {
            bounds.extend_with(position(slot).to_pos2());
        }
        bounds = bounds.expand2(vec2(CARD / 2. + 8., 33.));
        let focus = position(self.slots[&id]);
        self.camera
            .update(ui, content, &drag, bounds, changed.then_some(focus));
        let z = self.camera.scale;
        let origin = content.center() + self.camera.pan;
        let rect = |key: usize| {
            Rect::from_center_size(origin + position(self.slots[&key]) * z, vec2(CARD, 56.) * z)
        };
        let cards = Cards {
            ui,
            c,
            p: &painter,
            content,
            z,
        };
        let mut pick = None;
        for (&(from, to), &(edge, hits)) in &self.links {
            let color = if hits > 0 {
                t::success()
            } else if to == id {
                colors[0]
            } else if from == id {
                colors[2]
            } else {
                t::text_secondary()
            };
            let color = if from == id || to == id {
                color
            } else {
                t::with_alpha(color, 150)
            };
            let a = rect(from);
            let b = rect(to);
            let mid = if self.slots[&to].0 == self.slots[&from].0 + 1 {
                canvas::connect(&painter, a.right_center(), b.left_center(), color);
                a.right_center().lerp(b.left_center(), 0.5)
            } else {
                // Return edges and joins run in the gutters instead of crossing labels.
                let x = a.left() - 12. * z;
                let y = b.top() - 6. * z;
                let start = a.left_center();
                let end = b.center_top();
                let bend = pos2(x, y);
                painter.line(
                    vec![start, pos2(x, start.y), bend, pos2(end.x, y), end],
                    Stroke::new(1.5, color),
                );
                painter.add(Shape::convex_polygon(
                    vec![end, end - vec2(4., 6.), end - vec2(-4., 6.)],
                    color,
                    Stroke::NONE,
                ));
                bend
            };
            if cards.evidence(mid, color, from, to, id) {
                pick = Some(Pick::Edge(edge));
            }
        }
        for (&key, &(col, _)) in &self.slots {
            let card = rect(key);
            if !content.intersects(card) {
                continue;
            }
            let n = &c.nodes[key];
            let role = if key == id {
                1
            } else if self.links.contains_key(&(key, id)) {
                0
            } else if self.links.contains_key(&(id, key)) || col >= 0 {
                2
            } else {
                0
            };
            let detail = if key == id {
                format!("Selected · {} lines", n.lines)
            } else if c.file(key) == key {
                format!("{} lines", n.lines)
            } else {
                c.nodes[c.file(key)].label.clone()
            };
            if cards.paint(card, key, role, None, detail) {
                pick = Some(if key == id {
                    Pick::Inside
                } else {
                    Pick::Node(key)
                });
            }
        }
        pick
    }
}

struct Camera {
    scale: f32,
    pan: Vec2,
    manual: bool,
    fit: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            scale: 1.,
            pan: Vec2::ZERO,
            manual: false,
            fit: false,
        }
    }
}

impl Camera {
    fn zoom(&mut self, factor: f32, anchor: Vec2) {
        let next = (self.scale * factor).clamp(self.scale.min(0.16), 2.5);
        self.pan = anchor + (self.pan - anchor) * (next / self.scale);
        self.scale = next;
        self.manual = true;
    }
    fn update(&mut self, ui: &Ui, r: Rect, drag: &Response, bounds: Rect, selected: Option<Vec2>) {
        if !r.is_positive() {
            return;
        }
        if self.fit || drag.double_clicked() {
            self.scale = (r.width() / bounds.width())
                .min(r.height() / bounds.height())
                .min(1.);
            self.pan = -bounds.center().to_vec2() * self.scale;
            self.fit = false;
            self.manual = true;
        } else if !self.manual {
            // Keep the first node anchored. Grow symmetrically until labels
            // would become unreadable, then reveal only the necessary margin.
            let half = bounds.min.to_vec2().abs().max(bounds.max.to_vec2().abs());
            self.scale = (r.width() / (half.x * 2.))
                .min(r.height() / (half.y * 2.))
                .clamp(0.50, 1.);
        }
        if let Some(point) = selected {
            // Do not move the viewport merely because a visible node
            // became selected. Reveal the nearest new column only if clipped.
            let margin = if self.manual {
                vec2(CARD / 2. + 6., 32.)
            } else {
                vec2(PITCH + CARD / 2. + 8., t::MAP_ROW + 32.)
            };
            let half = r.size() * 0.5;
            let min = (point - margin).max(bounds.min.to_vec2()) * self.scale;
            let max = (point + margin).min(bounds.max.to_vec2()) * self.scale;
            let lower = -half - min;
            let upper = half - max;
            if lower.x <= upper.x {
                self.pan.x = self.pan.x.clamp(lower.x, upper.x);
            }
            if lower.y <= upper.y {
                self.pan.y = self.pan.y.clamp(lower.y, upper.y);
            }
        }
        if drag.dragged() {
            self.manual = true;
            self.pan += drag.drag_delta();
        }
        if let Some(pos) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|&p| r.contains(p) && ui.rect_contains_pointer(r))
        {
            let delta = ui.input(|i| i.smooth_scroll_delta().y);
            if delta != 0. {
                self.zoom((delta * 0.003).exp(), pos - r.center());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(left: &[usize], right: &[usize]) -> View {
        let mut v = View::default();
        for (incoming, keys) in [(true, left), (false, right)] {
            for &key in keys {
                v.links.insert((incoming, key), (key + 10, 0));
                if incoming {
                    v.incoming.push((key, 1));
                } else {
                    v.outgoing.push((key, 1));
                }
            }
        }
        v
    }

    #[test]
    fn following_callers_preserves_slots_siblings_and_shared_edges() {
        let mut map = Map::default();
        let filter = Filter::default();
        let start = view(&[2, 3], &[4]);
        map.expand(1, &start, filter, 3);
        let before = map.slots.clone();
        map.expand(2, &view(&[5], &[1, 6]), filter, 3);
        assert_eq!(map.slots[&5], (-2, 0));
        assert_eq!(map.slots[&2], (-1, 0));
        assert_eq!(map.slots[&1], (0, 0));
        for (id, pos) in before {
            assert_eq!(map.slots[&id], pos);
        }
        map.expand(3, &view(&[5], &[1]), filter, 3);
        map.expand(5, &view(&[1], &[2, 3]), filter, 3);
        assert_eq!(map.slots.len(), 6);
        assert_eq!(map.occupied.len(), 6);
        for edge in [(5, 2), (5, 3), (2, 1), (3, 1), (1, 4), (1, 5), (2, 6)] {
            assert!(map.links.contains_key(&edge));
        }
        let positions = map.slots.clone();
        map.expand(1, &start, filter, 3);
        assert_eq!(map.slots, positions);
    }

    #[test]
    fn full_list_can_add_a_caller_and_filter_changes_clear_old_evidence() {
        let mut map = Map::default();
        let many = view(&[2, 3, 4, 5], &[]);
        map.expand(1, &many, Filter::default(), 1);
        assert!(!map.slots.contains_key(&5));
        map.follow(1, 5, &many);
        map.expand(5, &view(&[6], &[]), Filter::default(), 1);
        assert_eq!(map.links[&(5, 1)], (15, 0));
        map.expand(
            5,
            &View::default(),
            Filter {
                exact: true,
                ..Default::default()
            },
            3,
        );
        assert_eq!(map.slots.len(), 1);
        assert!(map.links.is_empty());
    }

    #[test]
    fn repeated_visits_are_bounded_and_manual_zoom_keeps_the_pointer_anchor() {
        let mut map = Map::default();
        let many = view(&(2..=LIMIT + 10).collect::<Vec<_>>(), &[]);
        map.expand(1, &many, Filter::default(), LIMIT + 10);
        assert!(map.limited);
        assert_eq!(map.slots.len(), LIMIT);
        assert_eq!(map.occupied.len(), LIMIT);
        let anchor = vec2(-50., 25.);
        map.camera.zoom(1.5, anchor);
        assert_eq!(anchor * map.camera.scale + map.camera.pan, anchor);
    }
}
