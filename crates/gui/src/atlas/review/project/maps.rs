//! One camera and one union of link slots for both revisions.
use super::{t, tag_color, Report};
use crate::atlas::canvas::{connect, Camera};
use eframe::egui::*;

const PAGE: usize = 5;

#[derive(Default)]
pub(super) struct Maps {
    focus: String,
    names: Vec<String>,
    visible: Vec<usize>,
    query: String,
    only_related: bool,
    camera: Camera,
    page: usize,
    slots: [Vec<usize>; 2],
}

impl Maps {
    pub fn initialize(&mut self, r: &Report) {
        self.names = r.nodes.keys().cloned().collect();
        self.focus = self
            .names
            .iter()
            .max_by_key(|path| {
                let n = &r.nodes[*path];
                let changed = n
                    .incoming
                    .iter()
                    .chain(&n.outgoing)
                    .filter(|&&i| matches!(r.links[i].status, '+' | '-' | '~'))
                    .count();
                (
                    changed,
                    n.incoming.len() + n.outgoing.len(),
                    std::cmp::Reverse(*path),
                )
            })
            .cloned()
            .unwrap_or_default();
        self.filter(r);
    }

    fn filter(&mut self, r: &Report) {
        self.visible = (0..self.names.len())
            .filter(|&i| {
                let p = &self.names[i];
                (!self.only_related || r.nodes[p].status != ' ') && p.contains(&self.query)
            })
            .collect();
        if self.only_related && r.nodes.get(&self.focus).is_some_and(|n| n.status == ' ') {
            if let Some(&i) = self.visible.first() {
                self.focus = self.names[i].clone();
            }
        }
        self.layout(r);
    }

    fn layout(&mut self, r: &Report) {
        self.page = 0;
        let Some(node) = r.nodes.get(&self.focus) else {
            return;
        };
        for (slot, items) in self.slots.iter_mut().zip([&node.incoming, &node.outgoing]) {
            slot.clear();
            slot.extend(
                items
                    .iter()
                    .copied()
                    .filter(|&i| !self.only_related || r.links[i].status != ' '),
            );
            slot.sort_by_key(|&i| match r.links[i].status {
                ' ' => 2,
                '?' => 1,
                _ => 0,
            });
        }
    }

    pub fn show(&mut self, ui: &mut Ui, r: &Report, select: &mut impl FnMut(&[&str])) {
        if r.nodes.is_empty() {
            ui.weak("No supported files in either snapshot.");
            return;
        }
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .checkbox(&mut self.only_related, "Consequences only")
                .changed()
            {
                self.query.clear();
                self.filter(r);
            }
            ComboBox::from_id_salt("snapshot-focus")
                .width(270.)
                .selected_text(&self.focus)
                .show_ui(ui, |ui| {
                    if ui
                        .add(TextEdit::singleline(&mut self.query).hint_text("Find a file"))
                        .changed()
                    {
                        self.filter(r);
                    }
                    if self.visible.is_empty() {
                        ui.weak("No matching files.");
                    }
                    ScrollArea::vertical().max_height(225.).show_rows(
                        ui,
                        t::row_height(),
                        self.visible.len(),
                        |ui, range| {
                            for &i in &self.visible[range] {
                                let path = &self.names[i];
                                if ui
                                    .add(Button::selectable(*path == self.focus, path).truncate())
                                    .on_hover_text(path)
                                    .clicked()
                                {
                                    next = Some(path.clone());
                                    ui.close();
                                }
                            }
                        },
                    );
                });
            if matches!(r.nodes[&self.focus].status, '+' | '-' | '~')
                && ui.button("Open patch").clicked()
            {
                select(&[&self.focus]);
            }
            self.camera.controls(ui);
            let pages = self.slots[0].len().max(self.slots[1].len()).div_ceil(PAGE);
            if pages > 1 {
                if ui.add_enabled(self.page > 0, Button::new("Prev")).clicked() {
                    self.page -= 1;
                }
                ui.label(format!("{} / {pages}", self.page + 1));
                if ui
                    .add_enabled(self.page + 1 < pages, Button::new("Next"))
                    .clicked()
                {
                    self.page += 1;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for status in ['+', '-', '~', '?', ' '] {
                let (name, ink) = tag_color(ui, status);
                ui.colored_label(ink, format!("{} {name}", mark(status)));
            }
        });
        if self.only_related && self.visible.is_empty() && self.query.is_empty() {
            ui.weak("No affected files.");
            return;
        }
        let (bounds, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 346.), Sense::click_and_drag());
        let halves = split(bounds);
        let active = if ui
            .input(|i| i.pointer.hover_pos())
            .is_some_and(|p| p.x > bounds.center().x)
        {
            halves[1]
        } else {
            halves[0]
        };
        let shift = self.camera.transform(ui, active, &response) - active.center();
        let z = self.camera.scale;
        for (side, rect) in halves.into_iter().enumerate() {
            let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
            painter.rect_filled(rect, 8., t::surface_e0());
            let base = rect.center() + shift;
            let width = rect.width() * 0.285 * z;
            let size = vec2(width, 44. * z);
            let center = Rect::from_center_size(base, size);
            let status = r.nodes[&self.focus].status;
            let present = !matches!((side, status), (0, '+') | (1, '-'));
            for (dir, list) in self.slots.iter().enumerate() {
                let offset = (self.page * PAGE).min(list.len());
                let slots = &list[offset..list.len().min(offset + PAGE)];
                for (pos, &i) in slots.iter().enumerate() {
                    let rel = &r.links[i];
                    let incoming = dir == 0;
                    let path = if incoming { &rel.from } else { &rel.to };
                    let site = if side == 0 { &rel.before } else { &rel.after };
                    let delta = vec2(if incoming { -0.343 } else { 0.343 }, 0.) * rect.width() * z;
                    let row = pos as f32 - (slots.len() as f32 - 1.) / 2.;
                    let card = Rect::from_center_size(base + delta + vec2(0., row * 56. * z), size);
                    if let Some(ev) = site {
                        let (label, ink) = tag_color(ui, rel.status);
                        let (a, b) = if incoming {
                            (card.right_center(), center.left_center())
                        } else {
                            (center.right_center(), card.left_center())
                        };
                        connect(&painter, a, b, ink);
                        let sub =
                            format!("{} {label}  {}", mark(rel.status), ev.exact + ev.inferred);
                        draw(&painter, card, path, &sub, ink, z);
                        let hit = ui.interact(
                            card.intersect(rect),
                            ui.scope_id().with(("rev-card", side, i)),
                            Sense::click(),
                        );
                        hit.widget_info(|| {
                            WidgetInfo::labeled(
                                Role::Button,
                                true,
                                format!(
                                    "Focus {} {path} · {sub}",
                                    if side == 0 { "before" } else { "after" }
                                ),
                            )
                        });
                        if hit.has_focus() || hit.hovered() {
                            painter.rect_stroke(
                                card,
                                6.,
                                Stroke::new(2., t::text_primary()),
                                StrokeKind::Inside,
                            );
                        }
                        let hint = format!(
                            "{} depends on {}\n{} exact · {} by name · {}",
                            rel.from,
                            rel.to,
                            ev.exact,
                            ev.inferred,
                            ev.first_call.map_or("Import only".into(), |l| format!(
                                "First call at line {l}"
                            ))
                        );
                        if hit.on_hover_text(hint).clicked() {
                            next = Some(path.clone());
                        }
                    } else {
                        painter.rect_stroke(
                            card,
                            6.,
                            Stroke::new(1., t::border_subtle()),
                            StrokeKind::Inside,
                        );
                        painter.text(
                            card.center(),
                            Align2::CENTER_CENTER,
                            "No link",
                            FontId::proportional(11. * z),
                            t::text_muted(),
                        );
                    }
                }
            }
            let (name, ink) = tag_color(ui, status);
            if present {
                draw(
                    &painter,
                    center,
                    &self.focus,
                    &format!("{} {name}", mark(status)),
                    ink,
                    z,
                );
            } else {
                painter.text(
                    base,
                    Align2::CENTER_CENTER,
                    "File absent",
                    FontId::proportional(13.),
                    t::text_muted(),
                );
            }
            painter.rect_filled(
                Rect::from_min_size(rect.min, vec2(rect.width(), 32.)),
                6.,
                t::surface_e0(),
            );
            for (offset, label) in [
                (0.16, "Used by"),
                (0.5, if side == 0 { "BEFORE" } else { "AFTER" }),
                (0.84, "Uses"),
            ] {
                painter.text(
                    rect.min + vec2(rect.width() * offset, 17.),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(12.),
                    if offset == 0.5 {
                        t::info()
                    } else {
                        t::text_secondary()
                    },
                );
            }
        }
        ui.weak("Select a neighbor to focus both maps. Drag or scroll either side. Hover for counts and source lines.");
        if let Some(path) = next {
            self.focus = path;
            self.layout(r);
        }
    }
}
fn split(r: Rect) -> [Rect; 2] {
    let mut left = r;
    left.max.x = r.center().x - 4.;
    [left, left.translate(vec2(left.width() + 8., 0.))]
}
fn mark(status: char) -> &'static str {
    match status {
        '+' => "+",
        '-' => "−",
        '~' => "~",
        '?' => "·",
        _ => "=",
    }
}
fn draw(p: &Painter, r: Rect, path: &str, meta: &str, ink: Color32, z: f32) {
    p.rect_filled(r, 6., t::surface_e2());
    p.rect_filled(r, 6., t::with_alpha(ink, 14));
    p.rect_stroke(
        r,
        6.,
        Stroke::new(1., t::with_alpha(ink, 165)),
        StrokeKind::Inside,
    );
    let label = path.rsplit('/').next().unwrap_or(path);
    let clip = p.with_clip_rect(p.clip_rect().intersect(r.shrink(2.)));
    for (offset, text, size, color) in [(-9., label, 13., t::text_primary()), (9., meta, 11., ink)]
    {
        clip.text(
            r.center() + vec2(0., offset * z),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(size * z),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::changes::architecture::{Evidence, FileNode, Relation};

    #[test]
    fn both_maps_share_slots_without_filling_gaps_or_resetting_the_camera() {
        let mut r = Report::default();
        for (i, status) in [' ', '-', '+', '~', '?', ' '].into_iter().enumerate() {
            let path = format!("{i}.py");
            r.nodes.insert(
                path.clone(),
                FileNode {
                    status,
                    incoming: vec![i],
                    outgoing: vec![],
                },
            );
            r.links.push(Relation {
                from: "index.py".into(),
                to: path,
                status,
                before: (status != '+').then(Evidence::default),
                after: (status != '-').then(Evidence::default),
            });
        }
        r.nodes.insert(
            "index.py".into(),
            FileNode {
                status: '~',
                outgoing: (0..6).collect(),
                incoming: vec![],
            },
        );
        let mut maps = Maps::default();
        maps.initialize(&r);
        assert_eq!(maps.focus, "index.py");
        assert_eq!(maps.slots[1], [1, 2, 3, 4, 0, 5]);
        maps.camera.scale = 1.4;
        maps.page = 1;
        maps.only_related = true;
        maps.filter(&r);
        assert_eq!(maps.slots[1], [1, 2, 3, 4]);
        assert_eq!(maps.page, 0);
        assert_eq!(maps.camera.scale, 1.4);
        let panes = split(Rect::from_min_size(Pos2::ZERO, vec2(832., 320.)));
        assert_eq!(panes[0].size(), panes[1].size());
    }
}
