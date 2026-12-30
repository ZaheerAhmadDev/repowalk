//! Entry suggestions from the active index, with no synthetic call relationships.
use super::{
    egui, render, theme, App, Confidence, EdgeKind, FlowState, FlowTab, Index, Sequence, TracePick,
};
use std::collections::BTreeMap;

pub(super) fn example(idx: &Index) -> Option<(String, String)> {
    let lookup = repowalk_core::flow::CallerLookup::new(idx);
    let mut next = BTreeMap::<&str, Vec<&str>>::new();
    for edge in &idx.edges {
        if edge.kind != EdgeKind::Call
            || !matches!(edge.confidence, Confidence::Exact | Confidence::NameOnly)
        {
            continue;
        }
        let Some(source) = lookup.owner(&edge.caller, edge.line) else {
            continue;
        };
        if edge.callee != source.id && lookup.symbols().contains_key(edge.callee.as_str()) {
            next.entry(&source.id).or_default().push(&edge.callee);
        }
    }
    for targets in next.values_mut() {
        targets.sort_unstable();
        targets.dedup();
    }
    // Prefer an inspectable, two-hop route. Avoid cycles and direct shortcuts.
    for (&start, targets) in &next {
        for via in targets.iter().take(8) {
            if let Some(end) = next.get(via).and_then(|links| {
                links
                    .iter()
                    .take(8)
                    .find(|&&id| id != start && targets.binary_search(&id).is_err())
            }) {
                return Some((start.into(), (*end).into()));
            }
        }
    }
    next.first_key_value()
        .map(|(&a, b)| (a.into(), b[0].into()))
}

pub(super) fn prompt(ui: &mut egui::Ui, app: &mut App, idx: &Index, seq: &Sequence) {
    let f = &mut app.flow;
    let (title,body)=match seq{
        Sequence::PickEndpoints=>match f.tab{
            FlowTab::Trace if f.pick!=TracePick::None=>return,
            FlowTab::Trace if !f.trace_a.is_empty()=>("Choose the destination","Select End (B) to find the shortest indexed path from your starting function."),
            FlowTab::Trace=>("Where does this call go?","Choose a start and an end, or try a path found in this repository."),
            FlowTab::Waves=>("What can this function reach?","Each row adds one call hop from the entry point, up to three hops."),
            FlowTab::Feature=>("Which functions implement this feature?","Choose an entry point. Increase the depth to include calls farther from it."),
        },
        Sequence::NoPath=>("No path in this direction","Swap the endpoints or choose another destination. The index can miss runtime dispatch."),
        Sequence::UnknownSource=>("No calls found here","Choose an entry point with indexed calls."),
        Sequence::UnknownFeatureEntry=>("Entry missing","Choose a definition from the current index."),
        _=>return,
    };
    let pair = f.example.get_or_insert_with(|| example(idx));
    let mut pick = None;
    egui::Frame::new()
        .inner_margin(theme::space_4())
        .fill(theme::surface_e0())
        .corner_radius(theme::CORNER_MD)
        .stroke((1., theme::border_strong()))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.heading(title);
            ui.label(body);
            if let Some((start, end)) = pair {
                let name = render::display_name(idx, start);
                let label = if f.tab == FlowTab::Trace {
                    format!("Try {name} to {}", render::display_name(idx, end))
                } else {
                    format!("Start at {name}")
                };
                if ui.button(label).on_hover_text(start.as_str()).clicked() {
                    pick = Some((start.clone(), end.clone()));
                }
            }
        });
    if let Some((a, b)) = pick {
        match f.tab {
            FlowTab::Trace => {
                f.trace_a = a.clone();
                f.trace_b = b.clone();
                app.trace = Some((a, b));
                f.seeded_trace = app.trace.clone();
            }
            FlowTab::Waves => f.wave_source = a,
            FlowTab::Feature => f.feature_entry = a,
        }
        f.pick = TracePick::None;
        f.wave_pick = false;
        f.detail = None;
        f.playback.goto_step(0, 1);
    }
}

pub(super) fn summary(
    ui: &mut egui::Ui,
    idx: &Index,
    seq: &Sequence,
    step: usize,
    flow: &mut FlowState,
) {
    let summary = match seq {
        Sequence::Path(path) => format!(
            "Shortest indexed path   ·   {} calls",
            path.len().saturating_sub(1)
        ),
        Sequence::Waves(layers) => format!(
            "Hop {step}   ·   {} functions at this depth",
            layers[step].len()
        ),
        Sequence::Feature(slice) => format!(
            "Feature   ·   {} steps   ·   depth {}",
            slice.steps.len(),
            slice.steps[step].depth
        ),
        _ => return,
    };
    ui.horizontal_wrapped(|ui| {
        ui.strong(summary);
        if let Some(id) = seq.default_detail(step) {
            ui.colored_label(theme::accent(), render::display_name(idx, &id))
                .on_hover_text(id);
        }
        if let Sequence::Path(path) = seq {
            if ui.small_button("Show waves from start").clicked() {
                flow.switch_tab(FlowTab::Waves);
                flow.wave_source = path[0].clone();
                flow.playback.goto_step(0, 1);
                flow.detail = None;
            }
        }
    });
}

#[test]
fn example_follows_a_real_path_and_each_tab_resumes_its_step() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, _) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let (a, b) = example(&idx).expect("sample contains indexed calls");
    let mut flow = FlowState {
        trace_a: a.clone(),
        trace_b: b.clone(),
        ..Default::default()
    };
    let Sequence::Path(path) = super::sequence(&idx, &flow) else {
        panic!("suggestion must resolve")
    };
    assert_eq!(path.first(), Some(&a));
    assert_eq!(path.last(), Some(&b));
    assert!(path.len() > 1);
    flow.detail = Some(b.clone());
    flow.playback.playhead = 1.;
    flow.playback.playing = true;
    flow.switch_tab(FlowTab::Waves);
    assert!(!flow.playback.playing);
    assert_eq!(flow.playback.playhead, 0.);
    assert_eq!(flow.detail, None);
    flow.switch_tab(FlowTab::Feature);
    flow.detail = Some(a.clone());
    flow.switch_tab(FlowTab::Trace);
    assert_eq!(flow.playback.playhead, 1.);
    assert_eq!(flow.detail, Some(b));
    flow.switch_tab(FlowTab::Feature);
    assert_eq!(flow.detail, Some(a.clone()));
    flow.sync(&Some((a.clone(), a.clone())), None);
    assert_eq!(flow.detail, Some(a));
    flow.switch_tab(FlowTab::Trace);
    assert_eq!(flow.detail, None);
    assert_eq!(flow.playback.playhead, 0.);
    assert_eq!(example(&Index::new("")), None);
}
