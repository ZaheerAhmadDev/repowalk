//! A row describes one inferred interaction. Neighboring requests and routes
//! can be alternatives, so never infer an arrow from adjacency in the scan.
use super::super::journey::{Journey, Step};
use super::{egui, t, ScrollArea};
use egui::{pos2, vec2, Align2, Stroke, TextStyle, Ui};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Lane {
    Client,
    Http,
    Router,
    Code,
    Data,
}

const LABELS: [&str; 5] = ["Client", "HTTP", "Router", "Code", "Data"];

fn interaction(step: &Step) -> (Lane, Option<Lane>) {
    use Lane::*;
    match step.role {
        "UI event" => (Client, Some(Client)),
        "Request" => (Client, Some(Http)),
        "Route" => (Http, Some(Router)),
        "Handler" | "Middleware?" => (Router, Some(Code)),
        "Success response" | "Error response" => (Code, Some(Http)),
        "Call" | "Decision" | "Exception" | "Handler boundary" => (Code, Some(Code)),
        "Storage" | "Query" | "Environment" | "Flag" | "Config" => (Code, Some(Data)),
        _ => (
            match step.depth {
                0 => Client,
                1 => Router,
                _ => Code,
            },
            None,
        ),
    }
}

pub(super) fn show(ui: &mut Ui, j: &Journey, cursor: &mut usize, reveal: bool, visible: &[usize]) {
    ui.weak("Inferred from source in discovery order. Routes may be alternatives. Arrows show references, ? marks gaps. Select a row to inspect it.");
    let height = t::row_height();
    let pitch = height + ui.spacing().item_spacing.y;
    let font = TextStyle::Small.resolve(ui.style());
    let lane = font.size * 5.;
    let width = lane * LABELS.len() as f32;
    let diagram = ui.available_width() >= width + lane * 3.;
    let x = |left: f32, i: usize| left + (i as f32 + 0.5) * lane;
    if diagram {
        let (_, rect) = ui.allocate_space(vec2(width, height));
        for (i, label) in LABELS.iter().enumerate() {
            ui.painter().text(
                pos2(x(rect.left(), i), rect.center().y),
                Align2::CENTER_CENTER,
                label,
                font.clone(),
                t::text_secondary(),
            );
        }
    }
    let mut scroll = ScrollArea::vertical()
        .id_salt(("sequence", &j.path))
        .auto_shrink([false, true])
        .max_height(pitch * 10.);
    if reveal {
        scroll = scroll.vertical_scroll_offset(
            visible.partition_point(|i| i < cursor).saturating_sub(4) as f32 * pitch,
        );
    }
    scroll.show_rows(ui, height, visible.len(), |ui, range| {
        for &i in &visible[range] {
            let step = &j.steps[i];
            let (from, to) = interaction(step);
            let selected = i == *cursor;
            let ink = if to.is_none() {
                t::warning()
            } else if selected {
                t::accent()
            } else {
                t::text_secondary()
            };
            ui.horizontal(|ui| {
                if diagram {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(width, height), egui::Sense::CLICK);
                    if response.clicked() {
                        *cursor = i;
                    }
                    response
                        .on_hover_text(&step.detail)
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    let painter = ui.painter();
                    if selected {
                        painter.rect_filled(rect, 0., t::surface_selected());
                    }
                    for n in 0..LABELS.len() {
                        painter.vline(
                            x(rect.left(), n),
                            rect.center().y - pitch / 2. ..=rect.center().y + pitch / 2.,
                            Stroke::new(1., t::border_strong()),
                        );
                    }
                    let point = |l: Lane| pos2(x(rect.left(), l as usize), rect.center().y);
                    let start = point(from);
                    if let Some(to) = to {
                        let stroke = Stroke::new(if selected { 2. } else { 1. }, ink);
                        if from == to {
                            let offset = vec2(t::space_4(), t::space_1());
                            let top = start - vec2(0., offset.y);
                            let right = start + offset;
                            painter.line_segment([top, top + vec2(offset.x, 0.)], stroke);
                            painter.line_segment([top + vec2(offset.x, 0.), right], stroke);
                            painter.arrow(right, vec2(-offset.x, 0.), stroke);
                        } else {
                            painter.circle_filled(start, t::space_1(), ink);
                            painter.arrow(start, point(to) - start, stroke);
                        }
                    } else {
                        painter.text(
                            start,
                            Align2::CENTER_CENTER,
                            "?",
                            TextStyle::Heading.resolve(ui.style()),
                            ink,
                        );
                    }
                }
                let end = to.map_or("?", |l| LABELS[l as usize]);
                let label = format!(
                    "{} · {} → {} · {} · {}",
                    i + 1,
                    LABELS[from as usize],
                    end,
                    step.role,
                    step.detail
                );
                if ui
                    .add_sized(
                        [ui.available_width(), height],
                        egui::Button::new(&label)
                            .selected(selected)
                            .frame_when_inactive(selected)
                            .truncate(),
                    )
                    .on_hover_text(&label)
                    .clicked()
                {
                    *cursor = i;
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::{show_journey, Action, Index};
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    use repowalk_core::model::FileEntry;

    #[test]
    fn sequence_keeps_alternatives_and_gaps_selectable_and_links_exact_source() {
        let mut idx = Index::new(".");
        for path in ["client.js", "server.js"] {
            idx.files.push(FileEntry {
                path: path.into(),
                lang: "javascript".into(),
                mtime: 0,
                lines: 20,
                is_entrypoint: false,
            });
        }
        let step = |role, detail: &str, file, line, depth| Step {
            file,
            line,
            role,
            detail: detail.into(),
            depth,
            branches: (role == "Decision").then_some(repowalk_core::discover::Branches {
                yes: (17, 17),
                no: None,
            }),
            edge: None,
        };
        let j = Journey {
            path: "/buy".into(),
            requests: 1,
            routes: 2,
            steps: vec![
                step("Request", "fetch /buy", 0, 2, 0),
                step("Route", "GET /buy", 1, 3, 0),
                step("Gap", "missing callback", 1, 3, 1),
                step("Route", "POST /buy", 1, 8, 0),
                step("Handler", "pay", 1, 15, 1),
                step("Decision", "if", 1, 16, 2),
                step("Exception", "throw", 1, 17, 2),
            ],
            limited: false,
        };
        let mut h = Harness::builder()
            .with_size(vec2(730., 580.))
            .allow_missing_glyphs()
            .build_ui_state(
                move |ui, (cursor, sequence, action, focus)| {
                    show_journey(
                        ui,
                        &j,
                        (cursor, focus),
                        sequence,
                        Default::default(),
                        &idx,
                        action,
                    );
                },
                (0, false, None, super::super::JourneyFilter::default()),
            );
        h.get_by_label("Possible sequence").click();
        h.run_steps(3);
        h.get_by_label("Next decision").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 5);
        h.get_by_label("Assume false").click();
        h.run_steps(3);
        assert!(h.query_by_label("Next exception").is_none());
        h.get_by_label("Clear assumption").click();
        h.run_steps(3);
        h.get_by_label("Next exception").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 6);
        assert!(h.state().2.is_none());
        h.get_by_label_contains("Router → ? · Gap").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 2);
        assert!(h.state().2.is_none());
        h.get_by_label("Next route alternative").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 3);
        h.get_by_label("Next route alternative").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 1);
        h.get_by_role(eframe::egui::accesskit::Role::ComboBox)
            .click();
        h.run_steps(3);
        h.get_by_label("GET /buy · server.js:3").click();
        h.run_steps(3);
        assert_eq!(h.state().3.route, Some(1));
        assert!(h.query_by_label("Next decision").is_none());
        h.get_by_label("Next route alternative").click();
        h.run_steps(3);
        assert_eq!(h.state().3.route, Some(3));
        assert!(h.query_by_label_contains("Router → ? · Gap").is_none());
        h.get_by_label("Previous step").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 0);
        h.set_size(vec2(365., 600.));
        h.run_steps(3);
        h.get_by_label_contains("Route · POST /buy").click();
        h.run_steps(3);
        assert_eq!(h.state().0, 3);
        h.get_by_label("Next step").click();
        h.run_steps(3);
        h.get_by_label("Evidence list").click();
        h.run_steps(3);
        assert!(!h.state().1);
        assert_eq!(h.state().0, 4);
        h.get_by_label("Handler · server.js:15").click();
        h.run_steps(3);
        assert!(matches!(&h.state().2, Some(Action::Source(path, 15)) if path == "server.js"));
    }
}
