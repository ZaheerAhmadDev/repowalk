//! Deterministic three-column neighborhood. Only paint nodes that fit.
use super::{Catalog, Kind, View};
use crate::{icons, theme as t};
use eframe::egui::{epaint::CubicBezierShape, *};

pub(super) fn connect(p: &Painter, start: Pos2, end: Pos2, color: Color32) {
    let dx = vec2((end.x - start.x) * 0.52, 0.);
    p.add(CubicBezierShape::from_points_stroke(
        [start, start + dx, end - dx, end],
        false,
        Color32::TRANSPARENT,
        Stroke::new(1.5, color),
    ));
    p.circle_filled(start, 3., color);
    p.add(Shape::convex_polygon(
        vec![end, end - vec2(7., 4.), end - vec2(7., -4.)],
        color,
        Stroke::NONE,
    ));
}

/// Pan is relative to the center of the local view. Keep location state out
/// of Catalog so two histories can show the same node at different scales.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Camera {
    pan: [f32; 2],
    pub scale: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pan: [0.; 2],
            scale: 1.,
        }
    }
}
impl Camera {
    fn zoom(&mut self, by: f32, anchor: Vec2) {
        let next = (self.scale * by).clamp(0.7, 2.5);
        self.pan = (anchor + (Vec2::from(self.pan) - anchor) * (next / self.scale)).into();
        self.scale = next;
    }
    pub fn controls(&mut self, ui: &mut Ui) {
        if ui.button("−").on_hover_text("Zoom out").clicked() {
            self.zoom(0.85, Vec2::ZERO);
        }
        if ui
            .button(format!("{:.0}%", self.scale * 100.))
            .on_hover_text("Fit map · drag to pan, scroll to zoom")
            .clicked()
        {
            *self = Self::default();
        }
        if ui.button("+").on_hover_text("Zoom in").clicked() {
            self.zoom(1.0 / 0.85, Vec2::ZERO);
        }
    }
    pub(super) fn transform(&mut self, ui: &Ui, r: Rect, response: &Response) -> Pos2 {
        if !self.scale.is_finite()
            || !(0.7..=2.5).contains(&self.scale)
            || self.pan.iter().any(|p| !p.is_finite())
        {
            *self = Self::default();
        }
        let origin = r.center() + vec2(0., 12.);
        if response.dragged() {
            self.pan = (Vec2::from(self.pan) + response.drag_delta()).into();
        }
        if let Some(pos) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|&p| r.contains(p) && ui.rect_contains_pointer(r))
        {
            let delta = ui.input(|i| i.smooth_scroll_delta().y);
            if delta != 0. {
                self.zoom((delta * 0.003).exp(), pos - origin);
            }
        }
        if response.double_clicked() {
            *self = Self::default();
        }
        let limit = r.size() * self.scale * 0.48;
        let pan = Vec2::from(self.pan).clamp(-limit, limit);
        self.pan = pan.into();
        origin + pan
    }
}

pub enum Pick {
    Inside,
    Inspect,
    Node(usize),
    Edge(usize),
}
pub(super) struct Cards<'a> {
    pub ui: &'a Ui,
    pub c: &'a Catalog,
    pub p: &'a Painter,
    pub content: Rect,
    pub z: f32,
}

impl Cards<'_> {
    // The ordinary neighborhood can show a node on both sides. Inspector
    // keeps a single widget per ID even when its role changes.
    pub fn paint(
        &self,
        rect: Rect,
        key: usize,
        col: usize,
        column: Option<usize>,
        detail: String,
    ) -> bool {
        let Self {
            ui,
            c,
            p,
            content,
            z,
        } = *self;
        let colors = t::map_colors();
        let clipped = |rect: Rect| rect.intersect(content);
        if !content.intersects(rect) {
            return false;
        }
        let n = &c.nodes[key];
        let color = colors[col];
        let response = ui
            .interact(
                clipped(rect),
                ui.id().with(("atlas-node", column, key)),
                Sense::click(),
            )
            .on_hover_text(format!("{}\n{}", n.label, n.key))
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &n.label));
        let hot = response.hovered() || response.has_focus();
        if col == 1 || hot {
            p.rect_filled(rect.expand(4.), 11, t::with_alpha(color, 26));
        }
        p.rect_filled(
            rect,
            8,
            if hot {
                t::surface_hover()
            } else {
                t::surface_e2()
            },
        );
        p.rect_stroke(
            rect,
            8,
            Stroke::new(
                if col == 1 { 1.6 } else { 1. },
                t::with_alpha(color, if col == 1 || hot { 255 } else { 128 }),
            ),
            StrokeKind::Inside,
        );
        let icon = match n.kind {
            Kind::File(_) => icons::FILE,
            Kind::Folder => icons::FOLDER,
            Kind::Symbol(_) => icons::USAGE,
        };
        let mut x = rect.left() + t::space_2();
        if rect.width() > 155. && rect.height() >= 42. {
            let badge = Rect::from_center_size(pos2(x + 16., rect.center().y), Vec2::splat(30.));
            p.rect_filled(badge, 6, t::with_alpha(color, 30));
            p.text(
                badge.center(),
                Align2::CENTER_CENTER,
                icon,
                FontId::new(18., FontFamily::Name(icons::FONT_NAME.into())),
                color,
            );
            x += 40.;
        }
        let short = z < 0.86;
        let scale = z.clamp(0.84, 1.35);
        let text = p.with_clip_rect(clipped(rect.shrink2(vec2(3., 1.))));
        // A compact card can spend both rows on a long function name.
        // Ellipsize only when even that space is exhausted.
        let mut job = epaint::text::LayoutJob::simple(
            n.label.clone(),
            FontId::proportional(14. * scale),
            t::text_primary(),
            (rect.right() - x - 4.).max(1.),
        );
        job.wrap.max_rows = if short && rect.height() >= 27. { 2 } else { 1 };
        // Prefer separators such as underscores when a second row is available.
        job.wrap.break_anywhere = job.wrap.max_rows == 1;
        let galley = text.layout_job(job);
        let y = rect.center().y - galley.size().y / 2. - if short { 0. } else { 9. * scale };
        text.galley(pos2(x, y), galley, t::text_primary());
        if short {
            return response.clicked();
        }
        let detail = if z >= 1.45 && col != 1 && column.is_some() {
            format!("{detail} · {} lines", n.lines)
        } else {
            detail
        };
        text.text(
            pos2(x, rect.center().y + 10. * scale),
            Align2::LEFT_CENTER,
            detail,
            FontId::proportional(t::FONT_SMALL * scale),
            color,
        );
        response.clicked()
    }

    pub fn evidence(&self, mid: Pos2, ink: Color32, from: usize, to: usize, focus: usize) -> bool {
        let Self {
            ui, c, p, content, ..
        } = *self;
        let hit = Rect::from_center_size(mid, Vec2::splat(18.)).intersect(content);
        if !hit.is_positive() {
            return false;
        }
        let label = if from == focus {
            format!("Open evidence to {}", c.nodes[to].key)
        } else if to == focus {
            format!("Open evidence from {}", c.nodes[from].key)
        } else {
            format!("Open evidence {} to {}", c.nodes[from].key, c.nodes[to].key)
        };
        let button = ui
            .interact(hit, ui.id().with(("edge", from, to)), Sense::click())
            .on_hover_text("Open supporting source")
            .on_hover_cursor(CursorIcon::PointingHand);
        button.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &label));
        let active = button.hovered() || button.has_focus();
        let emphasis = if t::reduced_motion() {
            if active {
                1.
            } else {
                0.
            }
        } else {
            ui.ctx().animate_bool(button.id, active)
        };
        p.circle_filled(mid, 4. + 2. * emphasis, ink);
        if button.has_focus() {
            p.circle_stroke(mid, 8., Stroke::new(1.5, t::text_primary()));
        }
        button.clicked()
    }
}

pub(super) fn draw(
    ui: &mut Ui,
    c: &Catalog,
    id: usize,
    v: &View,
    camera: &mut Camera,
    expanded: bool,
) -> Option<Pick> {
    let width = ui.available_width();
    let height = if expanded {
        ui.available_height().max(112.)
    } else {
        (ui.available_height() * 0.56).clamp(112., 420.)
    };
    let (r, response) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
    let center = camera.transform(ui, r, &response);
    let z = camera.scale;
    let content = Rect::from_min_max(r.min + vec2(0., 30.), r.max);
    let p = ui.painter_at(r);
    p.rect_filled(r, 10, t::bg_base());
    for x in (12..width as usize).step_by(20) {
        for y in (12..height as usize).step_by(20) {
            p.circle_filled(r.min + vec2(x as f32, y as f32), 0.9, t::border_subtle());
        }
    }
    let colors = t::map_colors();
    let cap = (((height - 36.) / t::MAP_ROW) as usize).clamp(1, 5);
    let w = (width * 0.26).min(242.) * z;
    let focus = Rect::from_center_size(center, vec2(w, 58. * z));
    let title = p.clone();
    let p = p.with_clip_rect(content);
    let mut next = None;
    let cards = Cards {
        ui,
        c,
        p: &p,
        content,
        z,
    };
    let side_offset = width * 0.34 * z;
    for (col, label, items) in [
        (0, "USED BY", &v.incoming),
        (1, "FOCUS", &v.incoming),
        (2, "USES", &v.outgoing),
    ] {
        let x = center.x + (col as f32 - 1.) * side_offset;
        let count = cap.min(items.len());
        let label = if col == 1 {
            label.into()
        } else if items.len() > cap {
            format!("{label}   {count}/{}", items.len())
        } else {
            format!("{label}   {}", items.len())
        };
        title.text(
            pos2(x, r.top() + 18.),
            Align2::CENTER_CENTER,
            label,
            FontId::monospace(t::FONT_SMALL),
            colors[col],
        );
        if col == 1 {
            continue;
        }
        if items.is_empty() {
            p.text(
                pos2(x, center.y),
                Align2::CENTER_CENTER,
                "No links",
                FontId::proportional(t::FONT_BODY),
                t::text_muted(),
            );
        }
        for (i, &(key, num)) in items.iter().take(cap).enumerate() {
            let y = center.y + (i as f32 - (count - 1) as f32 / 2.) * t::MAP_ROW * z;
            let card = Rect::from_center_size(pos2(x, y), vec2(w, 52. * z));
            let (start, end) = if col == 0 {
                (card.right_center(), focus.left_center())
            } else {
                (focus.right_center(), card.left_center())
            };
            let &(edge, hits) = &v.links[&(col == 0, key)];
            let ink = if hits > 0 { t::success() } else { colors[col] };
            connect(&p, start, end, ink);
            let mid = start.lerp(end, 0.5);
            let (from, to) = if col == 0 { (key, id) } else { (id, key) };
            if cards.evidence(mid, ink, from, to, id) {
                next = Some(Pick::Edge(edge));
            }
            let detail = if hits > 0 {
                format!(
                    "Seen {hits}× · {num} link{}",
                    if num == 1 { "" } else { "s" }
                )
            } else if c.nodes[key].parent == id {
                "internal".to_string()
            } else {
                format!("{num} link{}", if num == 1 { "" } else { "s" })
            };
            if cards.paint(card, key, col, Some(col), detail) {
                next = Some(Pick::Node(key));
            }
        }
    }
    let focus_node = &c.nodes[id];
    let kind = match focus_node.kind {
        Kind::Folder => "folder",
        Kind::File(_) => "file",
        Kind::Symbol(_) => "symbol",
    };
    if cards.paint(
        focus,
        id,
        1,
        Some(1),
        format!(
            "{kind}  ·  {} line{}",
            focus_node.lines,
            if focus_node.lines == 1 { "" } else { "s" }
        ),
    ) {
        if !focus_node.children.is_empty() {
            next = Some(Pick::Inside);
        } else if matches!(focus_node.kind, Kind::Symbol(_) | Kind::File(_)) {
            next = Some(Pick::Inspect);
        }
    }
    next
}

/// The welcome illustration uses the same connector geometry as the map.
pub fn motif(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(240., 94.), Sense::hover());
    let p = ui.painter();
    let colors = t::map_colors();
    let center = r.center();
    for (side, color) in [(-1., colors[0]), (1., colors[2])] {
        for y in [-29., 29.] {
            let target = center + vec2(side * 96., y);
            let a = center + vec2(side * 22., 0.);
            let b = target - vec2(side * 18., 0.);
            if side < 0. {
                connect(p, b, a, color);
            } else {
                connect(p, a, b, color);
            }
            let tile = Rect::from_center_size(target, vec2(36., 26.));
            p.rect_filled(tile, 6, t::surface_e2());
            p.rect_stroke(tile, 6, (1., color), StrokeKind::Inside);
            p.text(
                target,
                Align2::CENTER_CENTER,
                icons::FILE,
                FontId::new(16., FontFamily::Name(icons::FONT_NAME.into())),
                color,
            );
        }
    }
    let tile = Rect::from_center_size(center, Vec2::splat(44.));
    p.rect_filled(tile.expand(6.), 14, t::accent_subtle(20));
    p.rect_filled(tile, 10, t::surface_selected());
    p.rect_stroke(tile, 10, (1.5, colors[1]), StrokeKind::Inside);
    p.text(
        center,
        Align2::CENTER_CENTER,
        icons::FOLDER_OPENED,
        FontId::new(24., FontFamily::Name(icons::FONT_NAME.into())),
        colors[1],
    );
}

/// Root overview: widths encode line count. Keep the complete, virtualized
/// list below for small files and directories outside the top six.
pub fn overview(ui: &mut Ui, c: &Catalog) -> Option<usize> {
    let mut next = None;
    let root = &c.nodes[0];
    let count = if ui.available_height() < 280. { 2 } else { 6 };
    for &key in c.largest.iter().take(count) {
        let n = &c.nodes[key];
        let color = t::module_color(&n.label);
        let (r, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), t::row_height()), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            r,
            4,
            if resp.hovered() {
                t::surface_hover()
            } else {
                t::surface_e0()
            },
        );
        let width = r.width() * n.lines as f32 / root.lines.max(1) as f32;
        p.rect_filled(
            Rect::from_min_size(r.left_bottom() - vec2(0., 2.), vec2(width.max(2.), 2.)),
            1,
            color,
        );
        p.with_clip_rect(r.shrink2(vec2(6., 0.)).with_max_x(r.right() - 90.))
            .text(
                r.left_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                &n.label,
                FontId::proportional(t::FONT_BODY),
                t::text_primary(),
            );
        p.text(
            r.right_center() - vec2(10., 0.),
            Align2::RIGHT_CENTER,
            format!("{} lines", n.lines),
            FontId::monospace(t::FONT_SMALL),
            t::text_secondary(),
        );
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &n.label));
        if resp.clicked() {
            next = Some(key);
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_pointer_anchor_and_respects_limits() {
        let mut c = Camera::default();
        let point = vec2(75., -20.);
        c.zoom(2., point);
        assert_eq!(Vec2::from(c.pan) + point * c.scale, point);
        c.zoom(10., point);
        assert_eq!(c.scale, 2.5);
        c.zoom(0.001, point);
        assert_eq!(c.scale, 0.7);
    }
}
