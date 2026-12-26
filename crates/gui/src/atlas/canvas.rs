//! Deterministic three-column neighborhood. Only paint nodes that fit.
use super::{Catalog, Kind, View};
use crate::{icons, theme as t};
use eframe::egui::{epaint::CubicBezierShape, *};

fn connect(p: &Painter, start: Pos2, end: Pos2, color: Color32) {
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

pub enum Pick {
    Node(usize),
    Edge(usize),
}
pub fn draw(ui: &mut Ui, c: &Catalog, id: usize, v: &View) -> Option<Pick> {
    let width = ui.available_width();
    let height = (ui.available_height() * 0.56).clamp(112., 420.);
    let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 10, t::bg_base());
    for x in (12..width as usize).step_by(20) {
        for y in (12..height as usize).step_by(20) {
            p.circle_filled(r.min + vec2(x as f32, y as f32), 0.9, t::border_subtle());
        }
    }
    let colors = t::map_colors();
    let cap = (((height - 36.) / t::MAP_ROW) as usize).clamp(1, 5);
    let w = (width * 0.26).min(242.);
    let center = r.center() + vec2(0., 12.);
    let focus = Rect::from_center_size(center, vec2(w, 58.));
    let mut next = None;
    let node = |rect: Rect, key: usize, col: usize, detail: String| {
        let n = &c.nodes[key];
        let color = colors[col];
        let response = ui
            .interact(rect, ui.id().with(("atlas-node", col, key)), Sense::click())
            .on_hover_text(&n.key)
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
        if w > 130. {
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
        let text = p.with_clip_rect(rect.shrink(4.));
        text.text(
            pos2(x, rect.center().y - 9.),
            Align2::LEFT_CENTER,
            &n.label,
            FontId::proportional(14.),
            t::text_primary(),
        );
        text.text(
            pos2(x, rect.center().y + 10.),
            Align2::LEFT_CENTER,
            detail,
            FontId::proportional(t::FONT_SMALL),
            color,
        );
        response.clicked()
    };
    let side_offset = width * 0.34;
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
        p.text(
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
            let y = center.y + (i as f32 - (count - 1) as f32 / 2.) * t::MAP_ROW;
            let card = Rect::from_center_size(pos2(x, y), vec2(w, 52.));
            let (start, end) = if col == 0 {
                (card.right_center(), focus.left_center())
            } else {
                (focus.right_center(), card.left_center())
            };
            let &(edge, hits) = &v.links[&(col == 0, key)];
            let ink = if hits > 0 { t::success() } else { colors[col] };
            connect(&p, start, end, ink);
            let mid = start.lerp(end, 0.5);
            let button = ui
                .interact(
                    Rect::from_center_size(mid, Vec2::splat(18.)),
                    ui.id().with(("edge", col, key)),
                    Sense::click(),
                )
                .on_hover_text("Open supporting source")
                .on_hover_cursor(CursorIcon::PointingHand);
            p.circle_filled(mid, if button.hovered() { 6. } else { 4. }, ink);
            if button.clicked() {
                next = Some(Pick::Edge(edge));
            }
            let detail = if hits > 0 {
                format!("Seen {hits}× · {num} links")
            } else if c.nodes[key].parent == id {
                "internal".to_string()
            } else {
                format!("{num} link{}", if num == 1 { "" } else { "s" })
            };
            if node(card, key, col, detail) {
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
    if node(
        focus,
        id,
        1,
        format!("{kind}  ·  {} lines", focus_node.lines),
    ) && !focus_node.children.is_empty()
    {
        next = Some(Pick::Node(focus_node.children[0]));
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
            Rect::from_min_size(r.min, vec2(width.max(3.), r.height())),
            4,
            t::with_alpha(color, 48),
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
