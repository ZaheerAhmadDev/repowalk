//! Motion and geometry shared across diagram lenses.
use super::interact::Layer;
use crate::theme as t;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Transition {
    from: Layer,
    to: Layer,
    start: f64,
}
impl Transition {
    pub(super) fn new(from: Layer, to: Layer, start: f64) -> Self {
        Self { from, to, start }
    }
    pub(super) fn sample(self, now: f64) -> (Layer, bool) {
        let progress =
            (((now - self.start) * 1000.) / t::TRANSITION_MS as f64).clamp(0., 1.) as f32;
        if progress >= 1. || t::reduced_motion() {
            return (self.to, true);
        }
        let f = t::ease_in_out(progress);
        (
            Layer {
                pan: self.from.pan + (self.to.pan - self.from.pan) * f,
                scale: egui::lerp(self.from.scale..=self.to.scale, f),
            },
            false,
        )
    }
}

/// Intersect the ray joining the centers with each card boundary. A covered
/// arrowhead at a card center makes the direction of a dependency ambiguous.
pub(super) fn ports(a: Rect, b: Rect) -> Option<(Pos2, Pos2)> {
    let delta = b.center() - a.center();
    if delta.length_sq() < 1. {
        return None;
    }
    let radius = |r: Rect| {
        let half = r.size() * 0.5;
        (half.x / delta.x.abs()).min(half.y / delta.y.abs())
    };
    let (x, y) = (radius(a), radius(b));
    (x + y < 1.).then_some((a.center() + delta * x, b.center() - delta * y))
}

pub(super) fn grid(p: &Painter, rect: Rect, layer: Layer) {
    let spacing = t::space_8() * layer.scale.clamp(0.8, 1.6);
    let offset = Vec2::new(
        layer.pan.x.rem_euclid(spacing),
        layer.pan.y.rem_euclid(spacing),
    );
    let color = t::with_alpha(t::text_muted(), 40);
    let start = rect.min + offset;
    if !rect.is_finite() || !rect.is_positive() {
        return;
    }
    for x in 0..=(rect.width() / spacing) as usize {
        for y in 0..=(rect.height() / spacing) as usize {
            p.circle_filled(start + egui::vec2(x as f32, y as f32) * spacing, 1., color);
        }
    }
}

/// Travel along the actual route at constant speed, including elbow segments.
fn point(path: &[Pos2], fraction: f32) -> Option<Pos2> {
    let length = path.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>();
    if length < 1. {
        return None;
    }
    let mut remaining = length * fraction;
    for pair in path.windows(2) {
        let segment = pair[0].distance(pair[1]);
        if segment > 0. && remaining <= segment {
            return Some(pair[0].lerp(pair[1], remaining / segment));
        }
        remaining -= segment;
    }
    path.last().copied()
}

pub(super) fn signal(p: &Painter, path: &[Pos2], color: Color32) {
    if t::reduced_motion()
        || !p
            .clip_rect()
            .intersects(Rect::from_points(path).expand(t::space_1()))
    {
        return;
    }
    let phase = p
        .ctx()
        .input(|i| (i.time * 500. / t::PULSE_MS as f64).fract() as f32);
    if let Some(pos) = point(path, phase) {
        p.circle_filled(pos, t::space_2(), t::with_alpha(color, 45));
        p.circle_filled(pos, t::space_1(), color);
        p.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ports_stop_at_edges_and_skip_overlaps() {
        let a = Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.));
        let b = a.translate(egui::vec2(0., 60.));
        assert_eq!(ports(a, b), Some((a.center_bottom(), b.center_top())));
        assert_eq!(ports(b, a), Some((b.center_top(), a.center_bottom())));
        assert_eq!(ports(a, a), None);
    }
    #[test]
    fn marker_travels_at_constant_speed_through_bends() {
        let path = [
            Pos2::ZERO,
            Pos2::ZERO,
            egui::pos2(10., 0.),
            egui::pos2(10., 30.),
        ];
        assert_eq!(point(&path, 0.5), Some(egui::pos2(10., 10.)));
    }
    #[test]
    fn motion_terminates_and_can_be_disabled() {
        let dest = Layer {
            scale: 2.,
            pan: Vec2::splat(10.),
        };
        let tween = Transition::new(Layer::default(), dest, 0.);
        let old = t::reduced_motion();
        t::set_reduced_motion(false);
        assert_eq!(tween.sample(0.).0, Layer::default());
        assert_eq!(tween.sample(1.), (dest, true));
        t::set_reduced_motion(true);
        assert_eq!(tween.sample(0.), (dest, true));
        t::set_reduced_motion(old);
    }
}
