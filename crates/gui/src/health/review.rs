//! Source-backed review queues. Order comes from measured values, not a health score.
use super::{goto, theme as t, App, Cache};
use eframe::egui::{self, RichText, Ui};
use repowalk_core::{
    analysis::Analysis,
    complexity,
    metrics::Metrics,
    model::{Confidence, Index},
};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Report {
    rows: [Vec<Row>; 4],
    confidence: [usize; 4],
}
struct Row {
    title: String,
    detail: String,
    location: Option<(String, usize)>,
    search: String,
    value: u32,
}

impl Row {
    fn new(title: String, detail: String, location: Option<(String, usize)>, value: u32) -> Self {
        let search = format!(
            "{} {} {}",
            title,
            detail,
            location.as_ref().map_or("", |l| &l.0)
        )
        .to_lowercase();
        Self {
            title,
            detail,
            location,
            search,
            value,
        }
    }
}

impl Report {
    pub(super) fn build(
        idx: &Index,
        analysis: Option<&Analysis>,
        metrics: &Metrics,
        app: &App,
    ) -> Self {
        let mut report = Self::default();
        let symbols: HashMap<_, _> = idx.symbols.iter().map(|s| (s.id.as_str(), s)).collect();
        let title = |id: &str| {
            symbols
                .get(id)
                .map_or_else(|| id.to_owned(), |s| s.name.clone())
        };
        if let Some(a) = analysis {
            for h in complexity::hotspots(a, 0) {
                report.rows[0].push(Row::new(
                    title(&h.symbol),
                    format!(
                        "complexity {}  ·  {} cognitive  ·  {} nesting",
                        h.cyclomatic, h.cognitive, h.max_nesting
                    ),
                    Some((h.file, h.line)),
                    h.cyclomatic,
                ));
            }
            for v in complexity::unused_variables(a) {
                report.rows[3].push(Row::new(
                    v.name.clone(),
                    format!("{:?}  ·  no indexed reads", v.kind),
                    Some((v.file.clone(), v.decl_line)),
                    0,
                ));
            }
        }
        let files: std::collections::HashSet<_> =
            idx.files.iter().map(|file| file.path.as_str()).collect();
        for (group, members) in metrics.cycles.iter().enumerate() {
            for member in members {
                let location = symbols
                    .get(member.as_str())
                    .map(|s| (s.file.clone(), s.start_line))
                    .or_else(|| files.contains(member.as_str()).then(|| (member.clone(), 0)));
                report.rows[1].push(Row::new(
                    title(member),
                    format!("Group {}  ·  {} members", group + 1, members.len()),
                    location,
                    0,
                ));
            }
        }
        for (i, e) in idx.edges.iter().enumerate() {
            let bucket = match e.confidence {
                Confidence::Exact => 0,
                Confidence::NameOnly => 1,
                Confidence::Ambiguous => 2,
                Confidence::Unresolved => 3,
            };
            report.confidence[bucket] += 1;
            if bucket >= 2 {
                let c = &app.atlas.catalog;
                let location = if c.nodes.len() > 1 {
                    c.location(idx, i)
                        .map(|(f, l)| (f.to_owned(), l.unwrap_or(0)))
                } else {
                    None
                };
                report.rows[2].push(Row::new(
                    format!("{} → {}", title(&e.caller), title(&e.callee)),
                    format!("{:?}  ·  {:?}", e.kind, e.confidence),
                    location,
                    0,
                ));
            }
        }
        report
    }
}

#[derive(Default)]
pub(crate) struct Review {
    pub section: usize,
    pub(super) priorities: super::priorities::State,
    query: [String; 4],
    filter: Option<(usize, String)>,
    matches: Vec<usize>,
}

impl Review {
    pub(super) fn reset_analysis(&mut self) {
        self.filter = None;
        self.matches.clear();
        self.priorities = Default::default();
    }
}

const HELP:[&str;4]=[
    "Most complex functions first. Cyclomatic complexity counts independent paths. Review branches and missing tests.",
    "Each group contains mutually reachable nodes. Members are listed together, not in execution order.",
    "The index could not resolve these targets uniquely. Open the caller to check dynamic dispatch or missing imports.",
    "No reads were found by static analysis. Check callbacks and external use before removing a declaration.",
];

pub(super) fn show(ui: &mut Ui, app: &mut App, cache: &Cache, idx: &Index) -> bool {
    let report = &cache.report;
    let state = &mut app.health;
    let wide = ui.available_width() > t::SIDEBAR_MAX;
    ui.horizontal_wrapped(|ui| {
        ui.heading("Repository health");
        ui.weak(format!(
            "{} files   ·   {} lines   ·   {} symbols",
            idx.files.len(),
            cache.v1.total_loc,
            idx.symbols.len()
        ));
    });
    ui.add_space(t::space_2());
    let labels = [
        "Functions",
        "Cycle groups",
        "Uncertain links",
        "Unread variables",
    ];
    let counts = [
        report.rows[0].len(),
        cache.v1.cycles.len(),
        report.rows[2].len(),
        report.rows[3].len(),
    ];
    let columns = if wide { 4 } else { 2 };
    for row in 0..4 / columns {
        ui.columns(columns, |cols| {
            for (col, ui) in cols.iter_mut().enumerate() {
                let i = row * columns + col;
                let count = if cache.v2.is_none() && matches!(i, 0 | 3) {
                    "N/A".into()
                } else {
                    counts[i].to_string()
                };
                let active = state.section == i;
                let button =
                    egui::Button::new(RichText::new(format!("{}\n{}", labels[i], count)).strong())
                        .selected(active)
                        .fill(if active {
                            t::surface_selected()
                        } else {
                            t::surface_e0()
                        })
                        .stroke((
                            1.,
                            if active {
                                t::accent()
                            } else {
                                t::border_strong()
                            },
                        ));
                if ui
                    .add_sized(
                        [ui.available_width(), t::row_height() * 2. + t::space_2()],
                        button,
                    )
                    .on_hover_text(HELP[i])
                    .clicked()
                {
                    state.section = i;
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut state.section,
            4,
            format!("Guardrails  ·  {}", cache.findings.len()),
        );
        ui.selectable_value(&mut state.section, 5, "Modules & large files");
        ui.selectable_value(&mut state.section, 6, "Test priorities");
    });
    let total = idx.edges.len();
    if total > 0 {
        let colors = [t::success(), t::accent(), t::warning(), t::danger()];
        let (bar, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), t::space_2()),
            egui::Sense::hover(),
        );
        let mut left = bar.left();
        for (i, &n) in report.confidence.iter().enumerate() {
            let right = left + bar.width() * n as f32 / total as f32;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(left, bar.top()),
                    egui::pos2(right, bar.bottom()),
                ),
                0,
                colors[i],
            );
            left = right;
        }
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["Exact", "Name only", "Ambiguous", "Unresolved"]
                .iter()
                .enumerate()
            {
                ui.colored_label(colors[i], format!("{} {}", report.confidence[i], label));
            }
        });
    } else {
        ui.weak("No indexed relationships to measure.");
    }
    t::separator(ui);
    let section = state.section;
    if section == 6 {
        super::priorities::show(ui, app, idx);
        return true;
    }
    if section >= 4 {
        return false;
    }
    ui.strong(labels[section]);
    ui.label(RichText::new(HELP[section]).color(t::text_secondary()));
    if cache.v2.is_none() && matches!(section, 0 | 3) {
        ui.weak("Function and variable analysis is not available for this index.");
        return true;
    }
    let rows = &report.rows[section];
    if rows.is_empty() {
        ui.weak(
            [
                "No functions with control-flow data.",
                "No cycles in the indexed graph.",
                "No ambiguous or unresolved links.",
                "No unread variables detected.",
            ][section],
        );
        return true;
    }
    let query = &mut state.query[section];
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(query)
                .desired_width((ui.available_width() - t::space_8() * 2.).min(t::SIDEBAR_MAX))
                .hint_text("Filter by name, file or finding"),
        );
        if !query.is_empty() && ui.button("Clear").clicked() {
            query.clear();
        }
    });
    let filter = (section, query.trim().to_lowercase());
    if state.filter.as_ref() != Some(&filter) {
        state.matches = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.search.contains(&filter.1))
            .map(|(i, _)| i)
            .collect();
        state.filter = Some(filter);
    }
    ui.weak(format!(
        "{} of {} entries   ·   Select a row to open source",
        state.matches.len(),
        rows.len()
    ));
    let mut open = None;
    let height = if wide {
        t::row_height() * 2.
    } else {
        t::row_height() * 3.
    };
    egui::ScrollArea::vertical()
        .id_salt(("review", section, &*query))
        .auto_shrink([false, false])
        .show_rows(ui, height, state.matches.len(), |ui, range| {
            for &i in &state.matches[range] {
                let r = &rows[i];
                let file = r.location.as_ref().map_or_else(
                    || "Source unavailable".to_owned(),
                    |(f, l)| {
                        if *l == 0 {
                            f.clone()
                        } else {
                            format!("{f}:{l}")
                        }
                    },
                );
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), height),
                    egui::Sense::click(),
                );
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    t::CORNER_MD,
                    if response.hovered() {
                        t::surface_hover()
                    } else {
                        t::surface_e0()
                    },
                );
                let inner = rect.shrink2(egui::vec2(t::space_3(), 0.));
                let right = if wide {
                    inner.right() - inner.width().min(t::SIDEBAR_DEFAULT)
                } else {
                    inner.right()
                };
                let title_pos = inner.left_top() + egui::vec2(0., t::row_height() * 0.5);
                painter.with_clip_rect(inner.with_max_x(right)).text(
                    title_pos,
                    egui::Align2::LEFT_CENTER,
                    &r.title,
                    egui::FontId::proportional(t::FONT_BODY),
                    t::text_primary(),
                );
                let meta = if wide {
                    egui::pos2(inner.right(), title_pos.y)
                } else {
                    title_pos + egui::vec2(0., t::row_height())
                };
                painter.with_clip_rect(inner).text(
                    meta,
                    if wide {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    },
                    &r.detail,
                    egui::FontId::proportional(t::FONT_SMALL),
                    if r.value >= 20 {
                        t::warning()
                    } else {
                        t::accent()
                    },
                );
                painter.with_clip_rect(inner).text(
                    inner.left_bottom() - egui::vec2(0., t::row_height() * 0.5),
                    egui::Align2::LEFT_CENTER,
                    &file,
                    egui::FontId::monospace(t::FONT_SMALL),
                    t::text_secondary(),
                );
                if r.value > 0 {
                    let width = rect.width() * r.value as f32 / rows[0].value.max(1) as f32;
                    painter.line_segment(
                        [
                            rect.left_bottom(),
                            rect.left_bottom() + egui::vec2(width, 0.),
                        ],
                        (2., t::accent()),
                    );
                }
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, r.location.is_some(), &r.title)
                });
                if response.clicked() {
                    open = r.location.clone();
                }
                response.on_hover_text(format!("{}\n{}\n{file}", r.title, r.detail));
            }
        });
    if let Some((path, line)) = open {
        goto(app, path, (line != 0).then_some(line));
    }
    true
}
