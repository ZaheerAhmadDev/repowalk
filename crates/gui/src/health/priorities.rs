//! Keep evidence from the current static index separate from file-level Git history.
use super::{goto, theme as t, App};
use eframe::egui::{self, Ui};
use repowalk_core::{
    analysis::Analysis,
    changes::activity,
    model::{Confidence, EdgeKind, Index, SymbolKind},
    walk::test_path,
};
use std::{collections::HashMap, sync::mpsc};

#[derive(Default)]
struct Calls {
    exact: usize,
    tests: usize,
    example: Option<usize>,
}
struct Item {
    symbol: usize,
    complexity: u32,
    calls: Calls,
}
#[derive(Default)]
struct Report {
    items: Vec<Item>,
    lengths: [usize; 4],
    paths: [usize; 4],
    calls: usize,
    exact: usize,
}
fn bucket(n: usize, breaks: [usize; 3]) -> usize {
    breaks.partition_point(|&limit| n > limit)
}
impl Report {
    fn build(idx: &Index, analysis: Option<&Analysis>) -> Self {
        let mut report = Self::default();
        let mut ids = HashMap::new();
        for (i, s) in idx.symbols.iter().enumerate() {
            // Two declarations can start on the same line. Do not attribute
            // either declaration's callers or complexity to the other.
            ids.entry(s.id.as_str())
                .and_modify(|v| *v = None)
                .or_insert(Some(i));
        }
        let symbol = |id: &str| ids.get(id).copied().flatten();
        let mut inbound = HashMap::<usize, Calls>::new();
        for (pos, e) in idx
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == EdgeKind::Call)
        {
            report.calls += 1;
            if e.confidence != Confidence::Exact {
                continue;
            }
            report.exact += 1;
            let Some(to) = symbol(&e.callee) else {
                continue;
            };
            let row = inbound.entry(to).or_default();
            row.exact += 1;
            if symbol(&e.caller).is_some_and(|i| test_path(&idx.symbols[i].file)) {
                row.tests += 1;
                row.example.get_or_insert(pos);
            }
        }
        let complexity: HashMap<_, _> = analysis
            .into_iter()
            .flat_map(|a| &a.cfgs)
            .map(|c| (c.symbol.as_str(), c.cyclomatic))
            .collect();
        for (i, s) in idx.symbols.iter().enumerate() {
            if !matches!(s.kind, SymbolKind::Function | SymbolKind::Method)
                || test_path(&s.file)
                || symbol(&s.id) != Some(i)
            {
                continue;
            }
            if s.start_line > 0 && s.end_line >= s.start_line {
                report.lengths[bucket(s.end_line - s.start_line + 1, [20, 50, 100])] += 1;
            }
            let Some(&value) = complexity.get(s.id.as_str()) else {
                continue;
            };
            report.paths[bucket(value as usize, [5, 10, 20])] += 1;
            report.items.push(Item {
                symbol: i,
                complexity: value,
                calls: inbound.remove(&i).unwrap_or_default(),
            });
        }
        report.items.sort_by_key(|r| {
            (
                std::cmp::Reverse(r.complexity),
                std::cmp::Reverse(r.calls.exact),
                r.symbol,
            )
        });
        report
    }
}

struct History {
    commits: usize,
    files: HashMap<String, activity::File>,
}
impl From<activity::Activity> for History {
    fn from(a: activity::Activity) -> Self {
        Self {
            commits: a.commits,
            files: a
                .files
                .into_iter()
                .map(|mut f| (std::mem::take(&mut f.path), f))
                .collect(),
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    report: Option<Report>,
    pending: Option<mpsc::Receiver<Result<History, String>>>,
    history: Option<Result<History, String>>,
    no_test: bool,
    recent: bool,
    limit: usize,
}

fn distribution(ui: &mut Ui, title: &str, values: [usize; 4], labels: [&str; 4]) {
    ui.strong(title);
    let max = values.into_iter().max().unwrap_or_default().max(1);
    for (n, label) in values.into_iter().zip(labels) {
        ui.add(
            egui::ProgressBar::new(n as f32 / max as f32)
                .fill(t::surface_selected())
                .text(format!("{label}    {n}")),
        );
    }
}

pub(super) fn show(ui: &mut Ui, app: &mut App, idx: &Index) {
    let mut open = None;
    egui::ScrollArea::vertical()
        .id_salt("health-priorities")
        .show(ui, |ui| render(ui, app, idx, &mut open));
    if let Some((file, line)) = open {
        goto(app, file, Some(line));
    }
}

fn render(ui: &mut Ui, app: &mut App, idx: &Index, open: &mut Option<(String, usize)>) {
    let state = &mut app.health.priorities;
    let report = state
        .report
        .get_or_insert_with(|| Report::build(idx, app.analysis.as_deref()));

    ui.heading("Where should I add tests?");
    if report.calls > 0 {
        ui.label(format!(
            "{} of {} indexed call links resolve directly ({:.1}%).",
            report.exact,
            report.calls,
            100. * report.exact as f64 / report.calls as f64
        ));
    }
    ui.weak("Functions outside test paths, with unique IDs. Bar lengths compare counts within each chart.");
    ui.columns(2, |cols| {
        distribution(
            &mut cols[0],
            "Length in lines",
            report.lengths,
            ["1–20", "21–50", "51–100", "101+"],
        );
        distribution(
            &mut cols[1],
            "Cyclomatic complexity",
            report.paths,
            ["0–5", "6–10", "11–20", "21+"],
        );
    });
    if report.items.is_empty() {
        ui.weak("No function complexity data. Run Learn to refresh the analysis.");
        return;
    }
    ui.add_space(t::space_2());
    ui.weak("Most complex first. Direct links from test files are leads. Missing links can mean indirect calls, unrecognized tests or unresolved dispatch.");
    if let Some(rx) = &state.pending {
        match rx.try_recv() {
            Ok(result) => {
                state.history = Some(result);
                state.pending = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                state.history = Some(Err("History worker stopped".into()));
                state.pending = None;
            }
            Err(mpsc::TryRecvError::Empty) => {
                ui.spinner();
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        if ui
            .checkbox(&mut state.no_test, "No direct test links")
            .changed()
        {
            state.limit = 0;
        }
        if let (Some(root), Some(head)) = (&app.repo, &app.atlas.catalog.head) {
            if state.pending.is_none()
                && state.history.is_none()
                && ui.button("Load recent file changes").clicked()
            {
                let root = root.clone();
                let head = head.clone();
                let ctx = ui.ctx().clone();
                let (tx, rx) = mpsc::channel();
                state.pending = Some(rx);
                std::thread::spawn(move || {
                    let _ = tx.send(
                        activity::read(&root, &head, false)
                            .map(History::from)
                            .map_err(|e| e.to_string()),
                    );
                    ctx.request_repaint();
                });
            }
            if let Some(Ok(h)) = &state.history {
                if ui
                    .checkbox(&mut state.recent, "Files changed twice or more")
                    .changed()
                {
                    state.limit = 0;
                }
                ui.weak(format!(
                    "{} non-merge commits at {} · file changes may be outside this function.",
                    h.commits,
                    head.chars().take(9).collect::<String>()
                ));
            }
        }
        if let Some(Err(e)) = &state.history {
            ui.weak(e);
        }
    });
    let changes = state.history.as_ref().and_then(|r| r.as_ref().ok());
    let mut shown = 0;
    for item in &report.items {
        if state.no_test && item.calls.tests > 0 {
            continue;
        }
        let s = &idx.symbols[item.symbol];
        let history = changes.and_then(|a| a.files.get(&s.file));
        if state.recent && history.is_none_or(|f| f.commits() < 2) {
            continue;
        }
        if shown >= state.limit + 20 {
            if ui.button("Show 20 more").clicked() {
                state.limit += 20;
            }
            break;
        }
        shown += 1;
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui
                .link(&s.name)
                .on_hover_text("Inspect this function in Code")
                .clicked()
            {
                *open = Some((s.file.clone(), s.start_line));
            }
            ui.weak(format!("{}:{}", s.file, s.start_line));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "Complexity {} · {} direct calls in · {} from tests",
                item.complexity, item.calls.exact, item.calls.tests
            ));
            if let Some(pos) = item.calls.example {
                let edge = &idx.edges[pos];
                if ui.small_button("Open test call").clicked() {
                    if let Some(caller) = idx.symbols.iter().find(|s| s.id == edge.caller) {
                        *open = Some((caller.file.clone(), edge.line));
                    }
                }
            }
            if let Some(f) = history {
                ui.weak(format!(
                    "File · {} commits · +{} −{}",
                    f.commits(),
                    f.added,
                    f.removed
                ));
            }
        });
    }
    if shown == 0 {
        ui.weak("No matching functions. Clear a filter to broaden the list.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repowalk_core::{
        analysis::FunctionCfg,
        model::{Edge, Symbol},
    };
    #[test]
    fn test_priorities_require_exact_links_and_unique_targets() {
        let mut idx = Index::new(".");
        for file in ["src.py", "test_src.py"] {
            idx.symbols.push(Symbol {
                id: format!("{file}:1"),
                name: "fee".into(),
                kind: SymbolKind::Function,
                file: file.into(),
                start_line: 1,
                end_line: 21,
                signature: String::new(),
                doc: String::new(),
                container: None,
            });
        }
        let mut a = Analysis::new();
        a.cfgs.push(FunctionCfg {
            symbol: "src.py:1".into(),
            nodes: vec![],
            edges: vec![],
            cyclomatic: 11,
            max_nesting: 2,
            cognitive: 0,
        });
        for confidence in [Confidence::Exact, Confidence::NameOnly] {
            idx.edges.push(Edge {
                caller: "test_src.py:1".into(),
                callee: "src.py:1".into(),
                line: 4,
                kind: EdgeKind::Call,
                confidence,
            });
        }
        let r = Report::build(&idx, Some(&a));
        assert_eq!((r.exact, r.calls), (1, 2));
        assert_eq!(r.lengths, [0, 1, 0, 0]);
        assert_eq!(r.paths, [0, 0, 1, 0]);
        assert_eq!(r.items[0].calls.tests, 1);
        idx.symbols.push(idx.symbols[1].clone());
        assert_eq!(Report::build(&idx, Some(&a)).items[0].calls.tests, 0);
        idx.symbols.push(idx.symbols[0].clone());
        assert!(Report::build(&idx, Some(&a)).items.is_empty());
    }
}
