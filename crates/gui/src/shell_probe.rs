//! Headless probe of the real shell: drives the actual eframe app through
//! kittest (accesskit) so clicks/typing are exercised the way a user's mouse
//! and keyboard exercise them. These tests exist because the GUI can not be
//! visually verified from the agent side — they are the regression net for
//! "the button does nothing" / "the search box swallows my typing" bugs.
//!
//! Lives as a child module of `app` so it can read/write private app state.
use super::*;

use egui_kittest::{kittest::Queryable, Harness};

#[path = "window_close_probe.rs"]
mod window_close_probe;

#[path = "desktop_scale_probe.rs"]
mod desktop_scale_probe;

/// Build a harness around a real [`App`], sized like the desktop window.
fn harness() -> Harness<'static, App> {
    Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .allow_missing_glyphs()
        .build_eframe(|cc| App::new(cc))
}

/// A minimal but real index so panels that need one actually render.
fn sample_index() -> repowalk_core::model::Index {
    use repowalk_core::model::{FileEntry, Index, Symbol, SymbolKind};
    let mut idx = Index::new("/tmp/sample");
    idx.files.push(FileEntry {
        path: "src/main.rs".into(),
        lang: "rust".into(),
        lines: 42,
        mtime: 0,
        is_entrypoint: true,
    });
    idx.symbols.push(Symbol {
        id: "src/main.rs:10".into(),
        name: "run".into(),
        kind: SymbolKind::Function,
        signature: "fn run()".into(),
        doc: String::new(),
        start_line: 10,
        end_line: 12,
        container: None,
        file: "src/main.rs".into(),
    });
    idx
}

/// Print the whole accesskit tree — used to see what the shell exposes.
fn dump_tree(harness: &Harness<'static, App>) -> String {
    fn walk(node: &egui_kittest::kittest::AccessKitNode<'_>, depth: usize, out: &mut String) {
        let label = node.value().unwrap_or_default();
        out.push_str(&format!(
            "{}{:?} {:?}\n",
            "  ".repeat(depth),
            node.role(),
            label
        ));
        for child in node.children() {
            walk(&child, depth + 1, out);
        }
    }
    let mut out = String::new();
    walk(&harness.kittest_state().root(), 0, &mut out);
    out
}

#[test]
fn shell_exposes_toolbar_and_central_content() {
    let mut harness = harness();
    harness.run_steps(3);
    let tree = dump_tree(&harness);
    println!("=== ACCESSKIT TREE ===\n{tree}");

    // The toolbar must expose the four mode segments as buttons.
    assert!(
        harness.query_by_label("Graph").is_some(),
        "no 'Graph' toolbar button in tree:\n{tree}"
    );
    // The central pane must actually paint something in Text mode.
    assert!(
        tree.contains("Open a repository"),
        "central view painted nothing (Text mode, no repo):\n{tree}"
    );
}

#[test]
fn focus_in_graph_arms_the_camera_jump() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    let sel = Selection::Symbol("src/main.rs:10".into());
    harness.state_mut().focus_in_graph(sel.clone());

    assert_eq!(harness.state().mode, Mode::Graph);
    assert_eq!(harness.state().selection, Some(sel));
    assert_eq!(
        harness.state().pending_graph_focus.as_deref(),
        Some("src/main.rs:10"),
        "the renderer must receive the node to centre on"
    );
}

#[test]
fn palette_offers_graph_focus_and_call_sites_for_a_symbol() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().selection = Some(Selection::Symbol("src/main.rs:10".into()));

    let labels: Vec<String> = palette_actions(harness.state())
        .into_iter()
        .map(|a| a.label)
        .collect();
    assert!(
        labels.iter().any(|l| l == "Focus run in the graph"),
        "missing focus verb: {labels:?}"
    );
    assert!(
        labels.iter().any(|l| l == "Find call sites of run"),
        "missing call-site verb: {labels:?}"
    );
}

#[test]
fn regex_search_covers_symbols_and_paths_with_literal_fallback() {
    let idx = sample_index();
    let (hits, invalid) = sidebar::search::find(&idx, r"^R.N$|\.rs$", true);
    assert!(!invalid);
    assert_eq!(
        hits.iter()
            .map(|hit| hit.target.as_str())
            .collect::<Vec<_>>(),
        ["src/main.rs:10", "src/main.rs"]
    );
    let mut idx = idx;
    idx.files[0].path = "src/[draft].rs".into();
    let (hits, invalid) = sidebar::search::find(&idx, "[draft", true);
    assert!(invalid);
    assert_eq!(hits[0].path, "src/[draft].rs");
}

#[test]
fn graph_search_focus_lands_in_both_layouts_even_for_an_isolated_symbol() {
    use crate::graph::{filter::GraphLayout, render};

    for layout in [GraphLayout::Force, GraphLayout::Layered] {
        let mut harness = harness();
        harness.state_mut().index = Some(Arc::new(sample_index()));
        harness.run_steps(2);
        let mut graph = render::load_state(&harness.ctx);
        graph.layout = layout;
        render::save_state(&harness.ctx, graph);
        harness
            .state_mut()
            .focus_in_graph(Selection::Symbol("src/main.rs:10".into()));
        harness.run_steps(2);
        assert!(harness.state().pending_graph_focus.is_none());
        assert!(render::pulse_active(&harness.ctx));
        assert_eq!(render::load_state(&harness.ctx).shown_nodes, 1);
    }
}

#[test]
fn graph_directory_breadcrumb_returns_to_the_repository() {
    use crate::graph::{filter::GraphLayout, render};

    let mut harness = harness();
    harness.state_mut().index = Some(Arc::new(sample_index()));
    let mut graph = render::load_state(&harness.ctx);
    graph.layout = GraphLayout::Layered;
    graph.path = "src/main.rs".into();
    render::save_state(&harness.ctx, graph);
    harness.state_mut().set_mode(Mode::Graph);
    harness.run_steps(4);
    harness
        .get_by_role_and_label(accesskit::Role::Button, "Browse folders")
        .click();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(accesskit::Role::Button, "src")
        .click();
    harness.run_steps(3);
    assert_eq!(render::load_state(&harness.ctx).directory, "src");

    harness.get_by_label("Repository").click();
    harness.run_steps(3);
    let graph = render::load_state(&harness.ctx);
    assert!(graph.directory.is_empty());
    assert_eq!(graph.path, "src/main.rs");
    assert_eq!(graph.layout, GraphLayout::Layered);
}

#[test]
fn call_sites_panel_counts_only_calls_and_keeps_resolution_classes() {
    use repowalk_core::analysis::{Analysis, FunctionCfg, UseKind, UseSite};

    let mut harness = harness();
    let mut analysis = Analysis::new();
    // A declaration makes the symbol id "resolved" (the pipeline always emits
    // CFGs for functions; the split keys off declaration ids).
    analysis.cfgs.push(FunctionCfg {
        symbol: "src/main.rs:10".into(),
        nodes: Vec::new(),
        edges: Vec::new(),
        cyclomatic: 1,
        max_nesting: 0,
        cognitive: 0,
    });
    for (target, line, kind) in [
        ("src/main.rs:10", 20, UseKind::Call),
        ("run", 22, UseKind::Call),
        ("src/main.rs:10", 24, UseKind::TypeRef),
    ] {
        analysis.uses.push(UseSite {
            target: target.into(),
            file: "src/main.rs".into(),
            line,
            col: 4,
            kind,
            snippet: "run()".into(),
        });
    }
    harness.state_mut().index = Some(Arc::new(sample_index()));
    harness.state_mut().analysis = Some(Arc::new(analysis));
    harness.state_mut().show_call_sites("src/main.rs:10");
    harness.run_steps(4);
    for label in ["CALL SITES", "1 resolved", "1 name-only"] {
        assert!(harness.query_by_label(label).is_some(), "Missing {label}");
    }
}

#[test]
fn clicking_mode_segments_switches_mode() {
    let mut harness = harness();
    harness.run_steps(3);

    harness.get_by_label("Graph").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Graph,
        "Graph button did not switch mode"
    );

    harness.get_by_label("Flow").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Flow,
        "Flow button did not switch mode"
    );

    harness.get_by_label("Diagrams").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Diagrams,
        "Diagrams button did not switch mode"
    );

    harness.get_by_label("Code").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Text,
        "Code button did not switch mode"
    );
}

#[test]
fn search_box_accepts_typed_text() {
    let mut harness = harness();
    // Give the app an index + the search panel so the box exists.
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().sidebar_tab = crate::sidebar::Tab::Search;
    harness.run_steps(3);

    let tree = dump_tree(&harness);
    let input = harness
        .query_by_role(accesskit::Role::TextInput)
        .unwrap_or_else(|| panic!("search box (TextInput) missing from tree:\n{tree}"));
    input.click();
    input.type_text("run");
    harness.run_steps(3);

    assert_eq!(
        harness.state().query,
        "run",
        "typing into the search box did not reach app.query"
    );
}

#[test]
fn keyboard_can_open_the_last_ranked_search_hit() {
    let mut h = harness();
    let mut idx = sample_index();
    let template = idx.symbols.pop().unwrap();
    for line in 1..=12 {
        let mut symbol = template.clone();
        symbol.name = format!("run_{line}");
        symbol.start_line = line;
        symbol.end_line = line;
        symbol.id = format!("src/main.rs:{line}");
        idx.symbols.push(symbol);
    }
    let hits = repowalk_core::search::search(&idx, "run", 20);
    assert_eq!(hits.len(), 12);
    let app = h.state_mut();
    app.index = Some(Arc::new(idx));
    app.sidebar_tab = sidebar::Tab::Search;
    app.query = "run".into();
    h.run_steps(3);
    for _ in 0..13 {
        h.key_press(egui::Key::J);
        h.run_steps(2);
    }
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().list_cursor, 11);
    assert_eq!(
        h.state().selection,
        Some(Selection::Symbol(hits[11].target.clone()))
    );
}

#[test]
fn keyboard_opens_the_first_symbol_in_each_search_sort_order() {
    use repowalk_core::model::{Confidence, Edge, EdgeKind};

    let mut idx = sample_index();
    let template = idx.symbols.pop().unwrap();
    for (file, name, lines) in [
        ("fan.rs", "middle", 30),
        ("name.rs", "alpha", 20),
        ("loc.rs", "zulu", 10),
    ] {
        let mut symbol = template.clone();
        symbol.file = file.into();
        symbol.id = format!("{file}:10");
        symbol.name = name.into();
        let mut entry = idx.files[0].clone();
        entry.path = file.into();
        entry.lines = lines;
        idx.files.push(entry);
        idx.symbols.push(symbol);
    }
    idx.edges.push(Edge {
        caller: "name.rs:10".into(),
        callee: "fan.rs:10".into(),
        kind: EdgeKind::Call,
        confidence: Confidence::Exact,
        line: 10,
    });

    let mut h = harness();
    let app = h.state_mut();
    app.cached_metrics = Some(Arc::new(repowalk_core::metrics::compute(&idx)));
    app.index = Some(Arc::new(idx));
    app.sidebar_tab = sidebar::Tab::Search;

    for (sort, expected) in [
        (SortBy::Name, "name.rs:10"),
        (SortBy::Loc, "loc.rs:10"),
        (SortBy::FanIn, "fan.rs:10"),
    ] {
        h.state_mut().sort = sort;
        h.run_steps(3);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(
            h.state().selection,
            Some(Selection::Symbol(expected.into())),
            "{sort:?}"
        );
    }

    h.state_mut().sidebar_tab = sidebar::Tab::Onboard;
    h.state_mut().query = "alpha".into();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert!(matches!(h.state().selection, Some(Selection::File(_))));
}

/// The user's actual state: a real repo learned. Everything must paint and
/// respond here — this is the state the "nothing shows up" report came from.
#[test]
fn shell_with_indexed_repo_paints_and_responds() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/sample")
        .canonicalize()
        .expect("fixtures/sample must exist");
    let (idx, analysis) =
        repowalk_core::learn::learn(&repo, &|_: repowalk_core::learn::LearnProgress| {})
            .expect("sample repo must learn");

    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(idx));
    harness.state_mut().analysis = Some(std::sync::Arc::new(analysis));
    harness.run_steps(3);

    let tree = dump_tree(&harness);
    println!("=== TREE (indexed repo) ===\n{tree}");

    // Graph is an Explore lens. The injected index leaves the shell in Code.
    harness.get_by_label("Explore").click();
    harness.run_steps(3);
    harness.get_by_label("Graph").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Graph,
        "Graph button dead with a repo loaded"
    );
    harness.get_by_label("Code").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Text,
        "Code button dead with a repo loaded"
    );

    // Search typing still works with a repo loaded.
    harness.state_mut().sidebar_tab = crate::sidebar::Tab::Search;
    harness.run_steps(3);
    let input = harness
        .query_by_role(accesskit::Role::TextInput)
        .unwrap_or_else(|| panic!("search box missing with repo loaded:\n{tree}"));
    input.click();
    input.type_text("run");
    harness.run_steps(3);
    assert_eq!(
        harness.state().query,
        "run",
        "search box swallowed typing with a repo loaded"
    );
}

/// Small-window resilience: the shell must keep its toolbar buttons clickable
/// and its central view painted at every size the window manager may hand us.
#[test]
fn shell_survives_small_windows() {
    for (w, h) in [
        (1280.0, 800.0),
        (1024.0, 700.0),
        (860.0, 600.0),
        (760.0, 480.0),
        (640.0, 420.0),
        (420.0, 320.0),
    ] {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(w, h))
            .allow_missing_glyphs()
            .build_eframe(|cc| App::new(cc));
        harness.run_steps(3);
        let tree = dump_tree(&harness);

        assert!(
            harness.query_by_label("Graph").is_some(),
            "at {w}x{h}: the Graph toolbar button vanished:\n{tree}"
        );
        assert!(
            tree.contains("Open a repository"),
            "at {w}x{h}: central view painted nothing:\n{tree}"
        );

        // At reachable window sizes the open-card controls must stay inside
        // the viewport (they used to clip the right edge at 760x480).
        if w >= 760.0 && h >= 480.0 {
            let index_btn = harness
                .query_by_label("Open repository")
                .unwrap_or_else(|| panic!("at {w}x{h}: Open repository button missing:\n{tree}"));
            let r = index_btn.rect();
            assert!(
                r.left() >= 0.0 && r.right() <= w,
                "at {w}x{h}: Open repository button clips horizontally: {r:?}"
            );
        }

        harness.get_by_label("Graph").click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().mode,
            Mode::Graph,
            "at {w}x{h}: Graph button did not switch mode"
        );

        harness.get_by_label("Code").click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().mode,
            Mode::Text,
            "at {w}x{h}: Code button did not switch mode"
        );
    }
}

/// The Flow tab must explain its two endpoints *where the empty canvas is*,
/// not point at a sidebar section the reader has to hunt for.
#[test]
fn flow_view_explains_its_endpoints_in_place() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().mode = Mode::Flow;
    harness.run_steps(3);
    let tree = dump_tree(&harness);

    assert!(
        tree.contains("Trace a call path"),
        "flow trace card missing:\n{tree}"
    );
    assert!(tree.contains("Start (A)"), "A slot missing:\n{tree}");
    assert!(tree.contains("End (B)"), "B slot missing:\n{tree}");
    assert!(
        tree.contains("Select a function"),
        "empty endpoint state missing:\n{tree}"
    );
    assert_eq!(
        harness.query_all_by_label("choose…").count(),
        2,
        "expected a choose button for each endpoint:\n{tree}"
    );

    // Arming A must immediately offer functions (not an empty \"no matches\"
    // list) and with the sample index the one function is `run`.
    {
        let choose_a = harness.query_all_by_label("choose…").next().unwrap();
        choose_a.click();
    }
    harness.run_steps(3);
    let armed = dump_tree(&harness);
    assert!(
        armed.contains("run"),
        "armed picker should suggest the sample function:\n{armed}"
    );
}

/// Arming a picker with an empty query must offer functions immediately; an
/// empty result list used to read as if the repository had no functions.
#[test]
fn empty_picker_query_offers_functions() {
    let idx = sample_index();
    let hits = crate::flow::picker_hits(&idx, "", 6);
    assert_eq!(hits.len(), 1, "expected the sample function: {hits:?}");
    assert_eq!(hits[0].0, "src/main.rs:10");
}

/// Picking A hands straight over to B, then forms the shared trace pair.
#[test]
fn flow_endpoint_picking_advances_from_a_to_b_to_the_pair() {
    let mut harness = harness();
    let app = harness.state_mut();
    app.flow.pick = TracePick::PickA;
    crate::flow::assign_endpoint(app, "src/main.rs:10".into());
    assert_eq!(app.flow.trace_a, "src/main.rs:10");
    assert_eq!(
        app.flow.pick,
        TracePick::PickB,
        "after A the picker should wait for B"
    );

    crate::flow::assign_endpoint(app, "src/main.rs:10".into());
    assert_eq!(app.flow.trace_b, "src/main.rs:10");
    assert_eq!(app.flow.pick, TracePick::None);
    assert_eq!(
        app.trace,
        Some(("src/main.rs:10".into(), "src/main.rs:10".into()))
    );
}

/// Clicking through files replaces the clean preview tab instead of piling
/// up redundant tabs; unsaved work is never displaced.
#[test]
fn opening_files_reuses_a_clean_tab_but_keeps_a_dirty_one() {
    let mut harness = harness();
    let app = harness.state_mut();
    app.select(Selection::File("src/main.rs".into()));
    app.select(Selection::File("src/lib.rs".into()));
    assert_eq!(app.tabs.len(), 1, "clean preview tabs should be reused");
    assert_eq!(app.tabs[0].title(), "lib.rs");

    app.dirty_edits.insert("src/lib.rs".into());
    app.select(Selection::File("src/main.rs".into()));
    assert_eq!(app.tabs.len(), 2, "a dirty tab must survive the next open");
    assert!(app
        .tabs
        .iter()
        .any(|t| t.file.as_deref() == Some("src/lib.rs")));
}

#[test]
fn switching_repositories_preserves_dirty_tabs_until_commit() {
    let mut h = harness();
    let app = h.state_mut();
    app.repo = Some(PathBuf::from("original"));
    app.index = Some(Arc::new(sample_index()));
    for path in ["one.rs", "two.rs"] {
        app.open_in_tabs(path.into());
        app.editor_buffers
            .insert(path.into(), format!("edited {path}"));
        app.dirty_edits.insert(path.into());
    }
    let original_index = app.index.clone().unwrap();
    let assert_original = |app: &App| {
        assert_eq!(app.repo.as_deref(), Some(std::path::Path::new("original")));
        assert!(Arc::ptr_eq(app.index.as_ref().unwrap(), &original_index));
        assert_eq!(app.dirty_edits.len(), 2);
        for path in ["one.rs", "two.rs"] {
            assert!(app.dirty_edits.contains(path));
            assert_eq!(app.editor_buffers[path], format!("edited {path}"));
            assert!(app.tabs.iter().any(|tab| tab.file.as_deref() == Some(path)));
        }
    };
    let detached = app.repository_open.start_controlled("cancelled".into());
    assert_original(app);
    h.run_steps(3);
    h.get_by_label("Cancel opening").click();
    h.run_steps(3);
    let ready = || LearnedRepository::new(sample_index(), Analysis::new(), None);
    assert!(detached.send(Ok(ready())).is_err());
    h.run_steps(2);
    assert_original(h.state());
    assert!(h.query_by_label("Cancel opening").is_none());

    let app = h.state_mut();
    assert!(app
        .repository_open
        .start_controlled("failed".into())
        .send(Err("index failed".into()))
        .is_ok());
    app.poll_progress();
    assert_original(app);
    assert_eq!(app.error.as_deref(), Some("index failed"));

    for action in ["Keep editing", "Discard edits and switch"] {
        let app = h.state_mut();
        assert!(app
            .repository_open
            .start_controlled("next".into())
            .send(Ok(ready()))
            .is_ok());
        h.run_steps(3);
        assert_original(h.state());
        h.get_by_label(action).click();
        h.run_steps(3);
        if action == "Keep editing" {
            assert_original(h.state());
        }
    }
    let app = h.state();
    assert_eq!(app.repo.as_deref(), Some(std::path::Path::new("next")));
    assert!(app.dirty_edits.is_empty());
    assert!(app.editor_buffers.is_empty());
    assert_eq!(app.recent_repos.first().map(String::as_str), Some("next"));
}

/// First-run: with no repo selected there is no indexing run to report, so the
/// ghost "learning…" spinner must not float over the open-repo card.
#[test]
fn first_run_has_no_ghost_learning_spinner() {
    let mut harness = harness();
    harness.run_steps(3);
    let tree = dump_tree(&harness);
    assert!(
        tree.contains("Open a repository"),
        "open card missing:\n{tree}"
    );
    assert!(
        !tree.contains("learning…"),
        "ghost learning spinner painted before any repo was opened:\n{tree}"
    );
}

/// The empty-editor hint must send file-open to Quick open (Ctrl+P), not to
/// the command palette (Ctrl+K).
#[test]
fn empty_editor_hint_names_quick_open() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.run_steps(3);
    let tree = dump_tree(&harness);
    assert!(
        tree.contains("Ctrl+P"),
        "file-open hint should name Ctrl+P:\n{tree}"
    );
    assert!(
        !tree.contains("Ctrl+K"),
        "hint must not send file-open to the command palette:\n{tree}"
    );
}

/// A finished learn lands on Repo 101 ("where to start") rather than leaving
/// the empty Explorer in front of a fresh index.
#[test]
fn finishing_a_learn_lands_on_repo_101() {
    let mut harness = harness();
    assert!(harness
        .state_mut()
        .repository_open
        .start_controlled("sample".into())
        .send(Ok(LearnedRepository::new(
            sample_index(),
            Analysis::new(),
            None
        )))
        .is_ok());
    harness.state_mut().poll_progress();
    harness.run_steps(2);
    assert_eq!(
        harness.state().sidebar_tab,
        crate::sidebar::Tab::Onboard,
        "a finished learn should land on Repo 101"
    );
}

/// Ctrl+K must put the caret in the palette without a click: typing is a
/// global text event delivered to the focused widget, so this proves focus.
#[test]
fn command_palette_autofocuses_its_input() {
    let mut harness = harness();
    harness.state_mut().show_command_palette = true;
    harness.run_steps(3);
    let inputs: Vec<_> = harness
        .query_all_by_role(accesskit::Role::TextInput)
        .collect();
    assert!(
        inputs.iter().any(|n| n.is_focused()),
        "no text input holds focus with the palette open"
    );
    inputs[0].type_text("graph");
    harness.run_steps(2);
    assert_eq!(
        harness.state().palette_query,
        "graph",
        "the command palette input did not take focus on open"
    );
}

#[test]
fn palette_opens_the_selected_same_named_symbol_and_paths_without_changing_search() {
    let mut h = harness();
    let mut idx = sample_index();
    let mut second = idx.symbols[0].clone();
    second.id = "src/alt.rs:3".into();
    second.file = "src/alt.rs".into();
    second.start_line = 3;
    second.end_line = 3;
    let mut file = idx.files[0].clone();
    file.path = second.file.clone();
    idx.files.push(file);
    idx.symbols.push(second);
    let app = h.state_mut();
    app.index = Some(Arc::new(idx));
    app.show_sidebar = false;
    app.editor_buffers.insert(
        "src/main.rs".into(),
        format!("{}fn run() {{}}", "\n".repeat(9)),
    );
    app.editor_buffers
        .insert("src/alt.rs".into(), "\n\nfn run() {}".into());
    app.query = "prior search".into();
    app.search_regex = true;
    let search = |h: &mut Harness<'static, App>, query: &str| {
        h.state_mut().show_command_palette = true;
        h.run_steps(3);
        h.query_all_by_role(accesskit::Role::TextInput)
            .find(|n| n.is_focused())
            .unwrap()
            .type_text(query);
        h.run_steps(3);
    };
    search(&mut h, "run");
    assert!(h.query_by_label_contains("run · src/alt.rs:3").is_some());
    assert!(h.query_by_label_contains("run · src/main.rs:10").is_some());
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().reader.position.line, 10);
    assert_eq!(h.state().open_file.as_deref(), Some("src/main.rs"));
    search(&mut h, "here: RUN");
    assert!(h.query_by_label_contains("run · src/main.rs:10").is_some());
    assert!(h.query_by_label_contains("run · src/alt.rs:3").is_none());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    search(&mut h, "alt.rs");
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().open_file.as_deref(), Some("src/alt.rs"));
    search(&mut h, "here: RUN");
    assert!(h.query_by_label_contains("run · src/main.rs:10").is_none());
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().reader.position.line, 3);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().query, "prior search");
    assert!(h.state().search_regex);
}

#[test]
fn palette_reaches_notebook_then_opens_search_from_it() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    let actions = palette_actions(h.state());
    for (_, label, _) in workspace::DESTINATIONS {
        assert!(actions.iter().any(|a| a.label == format!("Go to {label}")));
    }
    let run = |h: &mut Harness<'static, App>, query: &str| {
        h.state_mut().show_command_palette = true;
        h.run_steps(3);
        h.query_all_by_role(accesskit::Role::TextInput)
            .find(|n| n.is_focused())
            .unwrap()
            .type_text(query);
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert!(!h.state().show_command_palette);
    };
    run(&mut h, "notebook");
    assert_eq!(h.state().workspace.page, Page::Saved);
    h.state_mut().show_sidebar = false;
    h.state_mut().atlas.expanded = true;
    run(&mut h, "focus search");
    assert_eq!(h.state().workspace.page, Page::Explore);
    assert_eq!(h.state().sidebar_tab, sidebar::Tab::Search);
    assert!(h.state().show_sidebar);
    assert!(!h.state().atlas.expanded);
    assert!(h
        .query_all_by_role(accesskit::Role::TextInput)
        .any(|n| n.is_focused()));
}

#[test]
fn search_opens_resolved_call_site_in_source() {
    use repowalk_core::analysis::{FunctionCfg, UseKind, UseSite};
    let mut h = harness();
    let idx = sample_index();
    let target = idx.symbols[0].id.clone();
    let mut analysis = Analysis::new();
    analysis.cfgs.push(FunctionCfg {
        symbol: target.clone(),
        nodes: vec![],
        edges: vec![],
        cyclomatic: 1,
        max_nesting: 0,
        cognitive: 0,
    });
    for (line, kind, id) in [
        (20, UseKind::Call, target.as_str()),
        (21, UseKind::Call, "run"),
        (22, UseKind::VarRead, target.as_str()),
    ] {
        analysis.uses.push(UseSite {
            target: id.into(),
            file: "src/caller.rs".into(),
            line,
            col: 4,
            kind,
            snippet: String::new(),
        });
    }
    let app = h.state_mut();
    let caller_source = format!("{}    run();", "\n".repeat(19));
    app.editor_buffers
        .insert("src/caller.rs".into(), caller_source.clone());
    app.editor_buffers
        .insert("src/main.rs".into(), "\n".repeat(9) + "fn run() {}");
    app.index = Some(Arc::new(idx));
    app.analysis = Some(Arc::new(analysis));
    app.sidebar_tab = crate::sidebar::Tab::Search;
    app.query = "run".into();
    h.run_steps(3);
    h.get_by_label("Open src/main.rs:10").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Show resolved call sites").click();
    h.run_steps(3);
    assert!(h.query_by_label("Open src/caller.rs:21:4").is_none());
    assert!(h.query_by_label("Open src/caller.rs:22:4").is_none());
    h.get_by_label("Open src/caller.rs:20:4").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().open_file.as_deref(), Some("src/caller.rs"));
    assert_eq!(h.state().editor_buffers["src/caller.rs"], caller_source);
    assert!(
        h.state().jump_line.is_none(),
        "editor must consume the line jump"
    );
    assert_eq!(h.state().reader.position.line, 20);
    h.get_by_label("Edit").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Save (Ctrl+S)").is_some());
    assert_eq!(h.state().selection, Some(Selection::Symbol(target)));
}

/// Ctrl+P must likewise put the caret in Quick open without a click.
#[test]
fn quick_open_autofocuses_its_input() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().show_quick_open = true;
    harness.run_steps(3);
    let inputs: Vec<_> = harness
        .query_all_by_role(accesskit::Role::TextInput)
        .collect();
    assert!(
        inputs.iter().any(|n| n.is_focused()),
        "no text input holds focus with quick open visible"
    );
    inputs[0].type_text("main");
    harness.run_steps(2);
    assert_eq!(
        harness.state().quick_open_query,
        "main",
        "the quick-open input did not take focus on open"
    );
}

/// An open overlay must swallow pointer input: clicking the dimmed background
/// dismisses the overlay instead of activating the tree/canvas behind it.
#[test]
fn overlays_block_click_through() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().show_quick_open = true;
    harness.run_steps(3);
    assert!(
        harness.state().show_quick_open,
        "quick open should be visible"
    );

    // A point far from the top-centred modal, over the sidebar/background.
    let pos = egui::pos2(24.0, 760.0);
    harness.hover_at(pos);
    harness.drag_at(pos);
    harness.drop_at(pos);
    harness.run_steps(3);

    assert!(
        !harness.state().show_quick_open,
        "a backdrop click should close quick open"
    );
    assert_eq!(
        harness.state().mode,
        Mode::Text,
        "the background click must not reach the view behind the overlay"
    );
}

/// The graph legend/filter strip must keep its controls on-screen at the
/// common 1280px width. The long encoding hints used to sit inline with the
/// filters and push the layout/relayout controls past the right edge.
#[test]
fn graph_toolbar_controls_stay_on_screen_at_1280() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().mode = Mode::Graph;
    harness.run_steps(4);

    let tree = dump_tree(&harness);
    let trace = harness
        .query_by_label("trace A to B")
        .unwrap_or_else(|| panic!("trace button missing from graph legend:\n{tree}"));
    let r = trace.rect();
    assert!(
        r.left() >= 0.0 && r.right() <= 1280.0,
        "trace button clips at 1280: {r:?}"
    );
    harness.get_by_label("Connections");
    harness.get_by_label("Layered");
    harness.get_by_label("Force").click();
    harness.run_steps(3);
    assert!(
        harness.query_by_label("relayout").is_some() || harness.query_by_label("re-tree").is_some(),
        "layout/relayout control missing from graph legend:\n{tree}"
    );
}

#[test]
fn layered_folder_breadcrumbs_use_the_full_cluster_path() {
    use crate::graph::{filter::GraphLayout, render};
    use repowalk_core::model::{Confidence, Edge, EdgeKind};

    let mut ctx = None;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .build_eframe(|cc| {
            ctx = Some(cc.egui_ctx.clone());
            App::new(cc)
        });
    let ctx = ctx.unwrap();
    let mut state = render::load_state(&ctx);
    state.layout = GraphLayout::Layered;
    let mut index = sample_index();
    let template = index.symbols.pop().unwrap();
    for folder in ["client/src", "server/src"] {
        state.collapsed.insert(folder.into());
        let mut caller = template.clone();
        caller.file = format!("{folder}/lib.rs");
        caller.id = format!("{}:10", caller.file);
        let mut callee = caller.clone();
        callee.id = format!("{}:20", caller.file);
        index.edges.push(Edge {
            caller: caller.id.clone(),
            callee: "client/src/lib.rs:20".into(),
            kind: EdgeKind::Call,
            confidence: Confidence::Exact,
            line: 10,
        });
        index.symbols.extend([caller, callee]);
    }
    render::save_state(&ctx, state);
    h.state_mut().index = Some(Arc::new(index));
    h.state_mut().set_mode(Mode::Graph);
    h.run_steps(5);
    let graph = |app: &App| {
        app.graph_state
            .as_ref()
            .unwrap()
            .1
            .g()
            .node_weights()
            .map(|node| (node.payload().id.clone(), node.location()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let nodes = graph(h.state());
    assert_eq!(nodes.len(), 2);
    let edge_count = |app: &App| app.graph_state.as_ref().unwrap().1.edge_count();
    assert_eq!(edge_count(h.state()), 1);
    let fill = crate::theme::with_alpha(crate::theme::module_color("server/src"), 46);
    let pos = h
        .output()
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.center()),
            _ => None,
        })
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .expect("server/src cluster is painted");
    h.hover_at(pos);
    h.drag_at(pos);
    h.run_steps(1);
    h.event(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(4);

    assert_eq!(
        render::load_state(&ctx).directory,
        "server/src",
        "{pos:?} {nodes:?}"
    );
    let focused = graph(h.state());
    assert_eq!(
        focused.keys().map(String::as_str).collect::<Vec<_>>(),
        ["server/src/lib.rs:10"]
    );
    assert_eq!(edge_count(h.state()), 0);
    h.get_by_label("server").click_accesskit();
    h.run_steps(3);
    assert_eq!(render::load_state(&ctx).directory, "server");
    assert!(graph(h.state()).contains_key("cluster:server/src"));
    assert_eq!(graph(h.state()).len(), 1);
    h.get_by_label("Repository").click_accesskit();
    h.run_steps(3);
    assert_eq!(
        graph(h.state()).keys().collect::<Vec<_>>(),
        nodes.keys().collect::<Vec<_>>()
    );
    assert_eq!(edge_count(h.state()), 1);
}

/// U1: the durable session must survive a save/load cycle through eframe's
/// storage exactly (repo, theme, sidebar, tabs, active tab, mode, panel).
#[test]
fn session_round_trips_through_storage() {
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemStorage(HashMap<String, String>);
    impl eframe::Storage for MemStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    let session = Session {
        repo: Some("/tmp/some-repo".to_owned()),
        theme: theme::ThemeMode::Light,
        show_sidebar: false,
        tabs: vec![
            crate::tabs::TabView {
                file: Some("src/main.rs".to_owned()),
                mode: Mode::Text,
                diagrams: diagrams::DiagramsTab::Control,
            },
            crate::tabs::TabView {
                file: Some("src/lib.rs".to_owned()),
                mode: Mode::Graph,
                diagrams: diagrams::DiagramsTab::Types,
            },
        ],
        active_tab: 1,
        mode: Mode::Graph,
        sidebar_tab: sidebar::Tab::Health,
        recent_repos: vec!["/tmp/a".to_owned(), "/tmp/b".to_owned()],
        graph_layout: crate::graph::filter::GraphLayout::Layered,
        density: theme::Density::Compact,
        reduce_motion: true,
    };

    let mut storage = MemStorage::default();
    eframe::set_value(&mut storage, SESSION_KEY, &session);
    let restored: Session = eframe::get_value(&storage, SESSION_KEY)
        .expect("a session written to storage must load back");
    assert_eq!(restored, session);
}

/// U1: restoring a session puts the tab strip, active tab, mode and side panel
/// back exactly as they were left.
#[test]
fn restore_reopens_the_saved_workspace() {
    let mut harness = harness();
    let session = Session {
        repo: harness
            .state()
            .repo
            .as_ref()
            .map(|p| p.to_string_lossy().to_string()),
        theme: theme::ThemeMode::Light,
        show_sidebar: true,
        tabs: vec![
            crate::tabs::TabView {
                file: None,
                mode: Mode::Text,
                diagrams: diagrams::DiagramsTab::Control,
            },
            crate::tabs::TabView {
                file: None,
                mode: Mode::Flow,
                diagrams: diagrams::DiagramsTab::Modules,
            },
        ],
        active_tab: 1,
        mode: Mode::Flow,
        sidebar_tab: sidebar::Tab::Map,
        ..Session::default()
    };

    session.restore_tabs_into(harness.state_mut());
    let app = harness.state();
    assert_eq!(app.tabs.len(), 2);
    assert_eq!(app.active_tab, 1);
    assert_eq!(app.mode, Mode::Flow);
    assert_eq!(app.sidebar_tab, sidebar::Tab::Map);
}

#[test]
fn repo_101_links_to_entry_points_beyond_the_preview() {
    let mut h = harness();
    let mut idx = sample_index();
    let template = idx.files.pop().unwrap();
    for n in 1..=6 {
        let mut file = template.clone();
        file.path = format!("service{n}/main.rs");
        idx.files.push(file);
    }
    let app = h.state_mut();
    app.cached_metrics = Some(Arc::new(repowalk_core::metrics::compute(&idx)));
    app.index = Some(Arc::new(idx));
    app.sidebar_tab = sidebar::Tab::Onboard;
    h.run_steps(3);
    h.get_by_label("Show all 6 entry points").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().sidebar_tab, sidebar::Tab::Map);
    assert!(h.query_all_by_label("service6/main.rs").next().is_some());
}

/// U1: the recent-repos list keeps the newest entries, never duplicates one,
/// and never grows past its cap.
#[test]
fn recent_repos_are_deduped_and_capped() {
    let mut harness = harness();
    let app = harness.state_mut();
    app.recent_repos.clear();
    for i in 0..(RECENT_LIMIT + 3) {
        app.remember_recent(std::path::Path::new(&format!("/tmp/repo-{i}")));
    }
    assert_eq!(app.recent_repos.len(), RECENT_LIMIT);
    assert_eq!(
        app.recent_repos[0],
        format!("/tmp/repo-{}", RECENT_LIMIT + 2),
        "the most recently opened repo must lead the list"
    );

    app.remember_recent(std::path::Path::new("/tmp/repo-3"));
    assert_eq!(app.recent_repos[0], "/tmp/repo-3");
    assert_eq!(
        app.recent_repos
            .iter()
            .filter(|r| r.as_str() == "/tmp/repo-3")
            .count(),
        1,
        "re-opening a repo must move it, not duplicate it"
    );
    assert_eq!(app.recent_repos.len(), RECENT_LIMIT);
}

/// U2: the reading view stitches all five sections for the open file.
#[test]
fn reading_view_stitches_the_file_sections() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().open_file = Some("src/main.rs".into());
    harness.state_mut().set_mode(Mode::Read);
    harness.run_steps(4);

    let tree = dump_tree(&harness);
    for label in ["SYMBOLS", "READING ORDER", "SELECTED SYMBOL"] {
        assert!(
            tree.contains(label),
            "reading view is missing {label:?}:\n{tree}"
        );
    }
    for label in [
        "Open CFG",
        "Open Types",
        "Flow for this file",
        "Open source",
    ] {
        assert!(
            harness.query_by_label(label).is_some(),
            "reading view is missing the {label:?} button:\n{tree}"
        );
    }
    assert!(
        tree.contains("run"),
        "the file's symbol `run` should be listed:\n{tree}"
    );
}

/// U2 accept 2: "Open CFG" carries the selected symbol into the diagram view.
#[test]
fn reading_view_footer_opens_the_selected_symbols_cfg() {
    let mut harness = harness();
    harness.state_mut().index = Some(std::sync::Arc::new(sample_index()));
    harness.state_mut().open_file = Some("src/main.rs".into());
    harness.state_mut().selection = Some(Selection::Symbol("src/main.rs:10".into()));
    harness.state_mut().set_mode(Mode::Read);
    harness.run_steps(4);

    harness.get_by_label("Open CFG").click();
    harness.run_steps(2);

    assert_eq!(harness.state().mode, Mode::Diagrams);
    assert_eq!(
        harness.state().diagrams.tab,
        diagrams::DiagramsTab::Control,
        "CFG must open the control-flow sub-tab"
    );
    assert_eq!(
        harness.state().selection,
        Some(Selection::Symbol("src/main.rs:10".into())),
        "the diagram must stay centred on the selected symbol"
    );
}

#[test]
fn search_focus_centers_and_pulses_in_both_graph_layouts() {
    use crate::graph::{filter::GraphLayout, render};
    use repowalk_core::model::{Confidence, Edge, EdgeKind};

    for layout in [GraphLayout::Force, GraphLayout::Layered] {
        let mut ctx = None;
        let mut h = Harness::builder()
            .with_step_dt(1.0 / 60.0)
            .with_size(egui::vec2(1280.0, 800.0))
            .build_eframe(|cc| {
                ctx = Some(cc.egui_ctx.clone());
                App::new(cc)
            });
        let ctx = ctx.unwrap();
        let mut state = render::load_state(&ctx);
        state.layout = layout;
        render::save_state(&ctx, state);
        let mut idx = sample_index();
        let mut caller = idx.symbols[0].clone();
        caller.file = "lib/caller.rs".into();
        caller.id = "lib/caller.rs:20".into();
        caller.name = "caller".into();
        idx.edges.push(Edge {
            caller: caller.id.clone(),
            callee: idx.symbols[0].id.clone(),
            line: 20,
            kind: EdgeKind::Call,
            confidence: Confidence::Exact,
        });
        idx.symbols.push(caller);
        let app = h.state_mut();
        app.index = Some(Arc::new(idx));
        app.sidebar_tab = sidebar::Tab::Search;
        app.query = "run".into();
        h.run_steps(3);
        h.get_by_label("Open src/main.rs:10").click_accesskit();
        h.run_steps(3);
        h.get_by_label("Focus in Graph").click();
        h.run_steps(4);
        assert_eq!(h.state().mode, Mode::Graph);
        assert_eq!(
            h.state().selection,
            Some(Selection::Symbol("src/main.rs:10".into()))
        );
        let pulse_id = egui::Id::unique("graph-focus-pulse");
        let pulse = || ctx.data(|data| data.get_temp::<(String, GraphLayout, f64)>(pulse_id));
        let started = pulse().unwrap_or_else(|| {
            panic!(
                "{layout:?}: {} {:?}",
                h.state().status,
                h.state().graph_state.as_ref().map(|(_, g)| g
                    .g()
                    .node_weights()
                    .map(|n| n.payload().id.clone())
                    .collect::<Vec<_>>())
            )
        });
        assert_eq!((&started.0[..], started.1), ("src/main.rs:10", layout));
        let target_color = crate::theme::module_color("src");
        assert_ne!(target_color, crate::theme::module_color("lib"));
        let target = h
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Circle(circle)
                    if circle.stroke.color == target_color
                        && circle.fill != egui::Color32::TRANSPARENT =>
                {
                    Some(circle)
                }
                _ => None,
            })
            .expect("the selected symbol's node must be painted");
        let (ring, canvas) = h
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Circle(circle)
                    if circle.stroke.width == 2.0
                        && circle.fill == egui::Color32::TRANSPARENT
                        && circle.radius >= target.radius + 5.0 =>
                {
                    Some((circle, shape.clip_rect))
                }
                _ => None,
            })
            .expect("the focus pulse must be painted");
        assert!(canvas.min.x > 100.0 && canvas.min.y > 100.0, "{canvas:?}");
        assert!(
            target.center.distance(canvas.center()) < 1.0,
            "{layout:?} node at {:?}, visible canvas centered at {:?}",
            target.center,
            canvas.center()
        );
        assert!(
            ring.center.distance(target.center) < 1.0,
            "{layout:?} pulse at {:?}, node at {:?}",
            ring.center,
            target.center
        );
        h.run_steps(3);
        assert_eq!(pulse(), Some(started));
        h.run_steps(60);
        assert!(pulse().is_none(), "the pulse should expire");
    }
}

#[test]
fn atlas_navigates_from_a_learned_index_to_the_source() {
    let mut h = harness();
    h.state_mut().adopt_repository(
        "sample".into(),
        LearnedRepository::new(sample_index(), Analysis::new(), None),
    );
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Atlas);
    h.get_by_label("Exact only").click();
    h.run_steps(2);
    h.get_by_label("File impact").click();
    h.run_steps(2);
    assert!(dump_tree(&h).contains("potential dependents"));
    h.get_by_label("Ask AI").click();
    h.run_steps(3);
    assert!(h.query_by_label("Send to local model").is_some());
    assert!(h.query_by_label("Hosted API").is_some());
}

#[test]
fn atlas_opens_indexed_file_and_returns_at_small_width() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(760., 480.))
        .build_eframe(|cc| App::new(cc));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    h.get_by_label("Open source").click();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Text);
    assert!(h.state().open_file.is_some());
    for lens in ["Atlas", "Graph", "Flow", "Diagrams"] {
        assert!(h.query_by_label(lens).is_none(), "duplicate lens {lens}");
    }
    h.get_by_label("Explore").click();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Atlas);
    for lens in ["Atlas", "Graph", "Flow", "Diagrams"] {
        assert!(h.query_by_label(lens).is_some(), "missing lens {lens}");
    }
    assert!(h.state().show_sidebar);
    assert!(h.query_by_label("Dependency map").is_some());
}

#[test]
fn atlas_evidence_routes_to_verified_call_site() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let a = h.state_mut();
    a.adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    a.atlas.follow(Some(&Selection::Symbol("tool.py:9".into())));
    h.run_steps(3);
    h.get_by_label("Inspect tool.py:6").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().open_file.as_deref(), Some("tool.py"));
    assert_eq!(h.state().mode, Mode::Text);
}

#[test]
fn atlas_tour_navigates_beyond_twenty_and_resets_on_switch() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(760., 480.))
        .build_eframe(|cc| App::new(cc));
    let mut idx = sample_index();
    for i in 0..80 {
        let mut file = idx.files[0].clone();
        file.path = format!("src/item_{i:02}.rs");
        file.is_entrypoint = false;
        idx.files.push(file);
    }
    let learned = LearnedRepository::new(idx, Default::default(), None);
    let twentieth = learned.catalog.tour[19].path.clone();
    let next = learned.catalog.tour[20].clone();
    let next_label = format!("21. {}", next.path);
    h.state_mut().adopt_repository("first".into(), learned);
    h.state_mut()
        .atlas
        .follow(Some(&Selection::File(twentieth.clone())));
    h.run_steps(3);
    h.get_by_label("Tour").click();
    h.run_steps(3);
    assert!(h.query_by_label("20 of 81").is_some());
    h.get_by_label("Next").click();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::File(next.path)));
    assert!(h.query_by_label("21 of 81").is_some());
    assert!(h.query_by_label(&next.why).is_some());
    h.get_by_label("Previous").click();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::File(twentieth)));
    h.key_press(egui::Key::J);
    h.run_steps(3);
    assert!(h.query_by_label("21 of 81").is_some());
    h.key_press(egui::Key::K);
    h.run_steps(3);
    assert!(h.query_by_label("20 of 81").is_some());

    h.get_by_role_and_label(accesskit::Role::Label, &next_label)
        .click();
    h.run_steps(3);
    assert!(h.query_by_label("21 of 81").is_some());

    h.state_mut().adopt_repository(
        "second".into(),
        LearnedRepository::new(sample_index(), Default::default(), None),
    );
    h.run_steps(3);
    h.get_by_label("Tour").click();
    h.run_steps(3);
    assert!(h.query_by_label("1 of 1").is_some());
}

#[test]
#[ignore = "opt-in local profiling with a disposable RW_BENCH_ROOT"]
fn atlas_frame_profile() {
    use std::time::Instant;

    let root = PathBuf::from(std::env::var_os("RW_BENCH_ROOT").expect("set RW_BENCH_ROOT"));
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let files = idx.files.len();
    let start = Instant::now();
    let learned = LearnedRepository::new(idx, analysis, None);
    let preparation = start.elapsed();
    let start = Instant::now();
    let mut h = harness();
    let shell = start.elapsed();
    let start = Instant::now();
    h.state_mut().adopt_repository(root, learned);
    let adoption = start.elapsed();
    let start = Instant::now();
    h.step();
    let first = start.elapsed();
    h.run_steps(2);
    h.get_by_label("Tour").click();
    h.run_steps(3);
    let catalog = h.state().atlas.catalog.clone();
    assert!(catalog.tour.len() >= 100);
    let mut frames = Vec::new();
    for i in 0..100 {
        let stop = &catalog.tour[i * catalog.tour.len() / 100];
        let selection = Selection::File(stop.path.clone());
        let start = Instant::now();
        h.state_mut().atlas.follow(Some(&selection));
        h.step();
        frames.push(start.elapsed());
        assert_eq!(h.state().selection.as_ref(), Some(&selection));
    }
    frames.sort_unstable();
    println!("files {files}, prepare {preparation:?}, shell {shell:?}, adopt {adoption:?}, first {first:?}, navigate p50 {:?}, p95 {:?}, max {:?}", frames[49], frames[94], frames[99]);
}

#[test]
fn project_overview_to_inspector_and_saved_filter() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .finish_open(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    h.get_by_label("Explore dependencies").click();
    h.run_steps(3);
    h.get_by_label("Exact only").click();
    h.run_steps(2);
    h.get_by_label("Pin map").click();
    h.run_steps(2);
    h.get_by_label("Inspector").click();
    h.run_steps(3);
    assert!(h.query_by_label("Edit file").is_some());
    h.get_by_label("Summary").click();
    h.run_steps(2);
    assert!(h.query_by_label("Static evidence").is_some());
    h.get_by_label("Impact").click();
    h.run_steps(2);
    h.get_by_label("Tests only").click();
    h.run_steps(2);
    h.get_by_label("Run").click();
    h.run_steps(2);
    assert!(h
        .query_by_label("No run loaded. Use Runtime on the map to import a call trace.")
        .is_some());
    h.get_by_label("Ask").click();
    h.run_steps(3);
    h.get_by_label("Hosted API").click();
    h.run_steps(2);
    h.get_by_label("Trace calls").click();
    h.run_steps(2);
    h.get_by_label("Local model").click();
    h.run_steps(2);
    assert_eq!(h.state().atlas.assistant.sends, 0);
    h.get_by_label("Source").click();
    h.run_steps(2);
    h.get_by_label("Canvas only").click();
    h.run_steps(3);
    assert!(h.state().atlas.expanded);
    assert!(h.query_by_label("Edit file").is_none());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label("Edit file").is_some());
    let path = match h.state().selection.as_ref().unwrap() {
        Selection::File(path) => path.clone(),
        _ => panic!("expected file"),
    };
    h.get_by_label("Exact only").click();
    h.run_steps(2);
    h.get_by_label("Notebook").click();
    h.run_steps(3);
    h.get_by_label(&path).click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Unpin").is_some());
    h.get_by_label("Health").click();
    h.run_steps(3);
    assert_eq!(h.state().workspace.page, Page::Health);
}

#[test]
fn atlas_source_focus_and_history_preserve_a_dirty_buffer() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let app = h.state_mut();
    app.adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    let path = "tool.py";
    app.atlas.follow(Some(&Selection::File(path.into())));
    app.workspace.inspector = true;
    h.run_steps(3);
    h.get_by_label("Edit file").click_accesskit();
    h.run_steps(2);
    let app = h.state_mut();
    app.editor_buffers
        .get_mut(path)
        .unwrap()
        .push_str("\n# local edit\n");
    app.dirty_edits.insert(path.into());
    app.set_mode(Mode::Atlas);
    h.run_steps(3);
    assert!(h.query_by_label_contains("Unsaved buffer").is_some());
    h.get_by_label_contains("def step_one():").click_accesskit();
    h.run_steps(3);
    assert_eq!(
        h.state().selection,
        Some(Selection::Symbol("tool.py:9".into()))
    );
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::File(path.into())));
    h.get_by_label("Forward").click_accesskit();
    h.run_steps(3);
    assert_eq!(
        h.state().selection,
        Some(Selection::Symbol("tool.py:9".into()))
    );
    assert!(h.state().dirty_edits.contains(path));
    assert!(h.state().editor_buffers[path].ends_with("# local edit\n"));
}

#[test]
fn atlas_drill_from_class_to_method_and_trace() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/basket");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    for label in [
        "Basket    ·    Class",
        "save    ·    Method",
        "Trace total ",
    ] {
        h.get_by_label("Drill down").click_accesskit();
        h.run_steps(3);
        h.get_by_label_contains(label).click_accesskit();
        h.run_steps(3);
    }
    assert!(h.query_by_label_contains("Indexed references").is_some());
}

#[test]
fn editor_save_keep_and_discard_round_trip_on_disk() {
    let mut h = harness();
    let root = std::env::temp_dir().join(format!(
        "rw-edits-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let path = "sample.py";
    let disk = root.join(path);
    std::fs::write(&disk, "old").unwrap();
    std::fs::write(root.join("next.py"), "next").unwrap();
    let app = h.state_mut();
    app.adopt_repository(
        root.clone(),
        LearnedRepository::new(sample_index(), Analysis::new(), None),
    );
    app.open_in_tabs(path.into());
    app.editor_buffers.insert(path.into(), "saved".into());
    app.dirty_edits.insert(path.into());
    app.save_open_file();
    assert_eq!(std::fs::read_to_string(&disk).unwrap(), "saved");
    assert!(!app.dirty_edits.contains(path));
    app.editor_buffers.insert(path.into(), "draft".into());
    app.dirty_edits.insert(path.into());
    app.request_close_tab(0);
    h.run_steps(3);
    h.get_by_label("Keep editing").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().editor_buffers[path], "draft");
    let app = h.state_mut();
    app.request_close_tab(0);
    // A newly opened file must not be discarded by a stale tab index.
    app.open_in_tabs("next.py".into());
    app.tabs.swap(0, 1);
    app.activate_tab(0);
    h.run_steps(3);
    h.get_by_label("Discard").click_accesskit();
    h.run_steps(3);
    let app = h.state_mut();
    assert_eq!(app.tabs[0].file.as_deref(), Some("next.py"));
    assert!(!app.editor_buffers.contains_key(path));
    assert!(!app.dirty_edits.contains(path));
    app.open_in_tabs(path.into());
    assert_eq!(app.editor_buffers[path], "saved");
    assert_eq!(std::fs::read_to_string(disk).unwrap(), "saved");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn atlas_accessible_connection_opens_source() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, a) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let app = h.state_mut();
    app.adopt_repository(root, LearnedRepository::new(idx, a, None));
    app.atlas
        .follow(Some(&Selection::Symbol("tool.py:9".into())));
    h.run_steps(3);
    h.get_by_label("Open evidence from tool.py:4")
        .click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().open_file.as_deref(), Some("tool.py"));
    assert_eq!(h.state().mode, Mode::Text);
}

#[test]
fn narrow_connections_follow_both_directions_and_back() {
    use repowalk_core::model::{Confidence, Edge, EdgeKind};
    let mut index = sample_index();
    let mut callee = index.symbols[0].clone();
    callee.id = "src/main.rs:21".into();
    callee.name = "execute".into();
    callee.start_line = 21;
    callee.end_line = 24;
    index.edges.push(Edge {
        caller: index.symbols[0].id.clone(),
        callee: callee.id.clone(),
        line: 11,
        kind: EdgeKind::Call,
        confidence: Confidence::Exact,
    });
    index.symbols.push(callee);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900., 900.))
        .build_eframe(|cc| App::new(cc));
    h.state_mut().index = Some(Arc::new(index));
    h.state_mut()
        .focus_in_graph(Selection::Symbol("src/main.rs:10".into()));
    h.run_steps(4);
    let next = h.get_by_role_and_label(accesskit::Role::Button, "execute");
    assert!(next.rect().right() <= 900.);
    next.click();
    h.run_steps(4);
    assert_eq!(
        h.state().selection,
        Some(Selection::Symbol("src/main.rs:21".into()))
    );
    assert_eq!(h.state().mode, Mode::Graph);
    h.get_by_label("Back").click();
    h.run_steps(4);
    assert_eq!(
        h.state().selection,
        Some(Selection::Symbol("src/main.rs:10".into()))
    );
    h.get_by_role_and_label(accesskit::Role::Button, "run")
        .click();
    h.run_steps(4);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().open_file.as_deref(), Some("src/main.rs"));
}

#[test]
fn unrelated_file_selection_does_not_dim_the_entire_graph() {
    use repowalk_core::model::{Confidence, Edge, EdgeKind};
    let mut h = harness();
    let mut idx = sample_index();
    idx.edges.push(Edge {
        caller: idx.symbols[0].id.clone(),
        callee: "helper".into(),
        line: 11,
        kind: EdgeKind::Call,
        confidence: Confidence::NameOnly,
    });
    h.state_mut().index = Some(Arc::new(idx));
    h.state_mut().set_mode(Mode::Graph);
    h.state_mut().selection = Some(Selection::File("other.rs".into()));
    h.run_steps(3);
    h.get_by_label("Layered").click();
    h.run_steps(4);
    let g = &h.state().graph_state.as_ref().unwrap().1;
    assert_eq!(g.node_count(), 2);
    assert!(g.g().node_weights().all(|node| !node.display().dimmed));
}

#[test]
fn bare_import_paths_open_the_indexed_file() {
    use repowalk_core::model::{Confidence, Edge, EdgeKind};
    let mut index = sample_index();
    let mut target = index.files[0].clone();
    target.path = "src/module.rs".into();
    index.files.push(target);
    index.edges.push(Edge {
        caller: "src/main.rs".into(),
        callee: "src/module.rs".into(),
        line: 0,
        kind: EdgeKind::Import,
        confidence: Confidence::Exact,
    });
    let mut h = harness();
    h.state_mut().index = Some(Arc::new(index));
    h.state_mut()
        .focus_in_graph(Selection::File("src/main.rs".into()));
    h.run_steps(3);
    h.get_by_role_and_label(accesskit::Role::Button, "src/module.rs")
        .click();
    h.run_steps(4);
    assert_eq!(
        h.state().selection,
        Some(Selection::File("src/module.rs".into()))
    );
    h.get_by_role_and_label(accesskit::Role::Button, "src/module.rs")
        .click();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().open_file.as_deref(), Some("src/module.rs"));
}

#[test]
fn workspace_history_restores_inspector_health_and_branching() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut().adopt_repository(
        root.clone(),
        LearnedRepository::new(idx.clone(), analysis.clone(), None),
    );
    h.state_mut()
        .atlas
        .follow(Some(&Selection::File("main.rs".into())));
    h.state_mut().workspace.inspector = true;
    h.run_steps(3);
    h.get_by_label("Summary").click_accesskit();
    h.run_steps(2);
    h.state_mut()
        .atlas
        .follow(Some(&Selection::File("util.rs".into())));
    h.run_steps(3);
    assert!(h.query_by_label_contains("Trail · 2").is_some());
    h.get_by_label("Health").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Repository health").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::File("util.rs".into())));
    assert!(h.query_by_label("Static evidence").is_some());
    assert!(h.query_by_label("Trail · 2").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::File("main.rs".into())));
    h.get_by_label("Overview").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Forward").click();
    h.run_steps(2);
    assert_eq!(h.state().workspace.page, Page::Overview);
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    h.get_by_label("Back").click();
    h.run_steps(2);
    assert_eq!(h.state().workspace.page, Page::Explore);
}

#[test]
fn health_review_opens_real_source_then_returns_to_the_report() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    h.get_by_label("Health").click_accesskit();
    h.run_steps(3);
    h.get_by_role_and_label(accesskit::Role::Button, "main")
        .click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().open_file.as_deref(), Some("main.rs"));
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Repository health").is_some());
    h.get_by_label("Forward").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().open_file.as_deref(), Some("main.rs"));
}

#[test]
fn inspector_follows_two_calls_and_reopens_the_previous_caller() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let id = |name: &str| {
        idx.symbols
            .iter()
            .find(|s| s.name == name && s.file.ends_with(".rs"))
            .unwrap()
            .id
            .clone()
    };
    let (main, helper, greet) = (id("main"), id("helper"), id("greet"));
    let app = h.state_mut();
    app.adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    app.atlas.follow(Some(&Selection::Symbol(main)));
    app.workspace.inspector = true;
    h.run_steps(3);
    h.get_by_label("Uses").click_accesskit();
    h.run_steps(2);
    for (name, target) in [("helper", &helper), ("greet", &greet)] {
        h.get_by_label_contains(&format!("{name}  ·  1  ·  {target}"))
            .click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().selection, Some(Selection::Symbol(target.clone())));
    }
    assert!(h.query_by_label("Trail · 3").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().selection, Some(Selection::Symbol(helper)));
    assert!(h
        .query_by_label_contains(&format!("greet  ·  1  ·  {greet}"))
        .is_some());
}

#[test]
fn inspector_caller_expands_in_place_and_keeps_the_previous_branch_clickable() {
    use repowalk_core::model::{Confidence, Edge, EdgeKind};
    let mut idx = sample_index();
    for (name, line) in [("parse", 15), ("load", 20), ("start", 25), ("other", 30)] {
        let mut sym = idx.symbols[0].clone();
        sym.name = name.into();
        sym.id = format!("src/main.rs:{line}");
        sym.start_line = line;
        sym.end_line = line + 2;
        idx.symbols.push(sym);
    }
    for (caller, callee) in [(10, 15), (20, 10), (25, 20), (30, 10)] {
        idx.edges.push(Edge {
            caller: format!("src/main.rs:{caller}"),
            callee: format!("src/main.rs:{callee}"),
            line: caller + 1,
            kind: EdgeKind::Call,
            confidence: Confidence::Exact,
        });
    }
    let mut h = harness();
    let app = h.state_mut();
    app.adopt_repository(
        "sample".into(),
        LearnedRepository::new(idx, Analysis::new(), None),
    );
    app.editor_buffers
        .insert("src/main.rs".into(), "// source\n".repeat(42));
    app.atlas
        .follow(Some(&Selection::Symbol("src/main.rs:10".into())));
    app.workspace.inspector = true;
    app.show_sidebar = false;
    h.run_steps(3);
    h.get_by_label("Used by").click_accesskit();
    h.run_steps(3);
    let center = h
        .get_by_label("Open evidence from src/main.rs:20")
        .rect()
        .center();
    assert!(center.y < h.get_by_label_contains("Evidence   ").rect().top());
    h.get_by_label_contains("load  ·  1  ·  src/main.rs:20")
        .click_accesskit();
    h.run_steps(3);
    let next = h
        .get_by_label("Open evidence from src/main.rs:25")
        .rect()
        .center();
    let retained = h
        .get_by_label("Open evidence to src/main.rs:10")
        .rect()
        .center();
    assert!(next.x < retained.x);
    assert!(h
        .query_by_label("Open evidence src/main.rs:30 to src/main.rs:10")
        .is_some());
    assert!(h
        .query_by_label("Open evidence src/main.rs:10 to src/main.rs:15")
        .is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    let restored = h
        .get_by_label("Open evidence from src/main.rs:20")
        .rect()
        .center();
    assert!((restored - retained).length() < 1.);
    h.get_by_label("Open evidence src/main.rs:25 to src/main.rs:20")
        .click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().mode, Mode::Text);
    assert_eq!(h.state().open_file.as_deref(), Some("src/main.rs"));
}

#[test]
fn destination_pairs_keep_the_reading_position_and_unsaved_source() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let path = idx.symbols[0].file.clone();
    let mut src = std::fs::read_to_string(root.join(&path)).unwrap();
    src.push_str("\n\n");
    let a = h.state_mut();
    a.adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    a.editor_buffers.insert(path.clone(), src.clone());
    a.dirty_edits.insert(path.clone());
    a.goto_file(path.clone(), Some(2), Some(Selection::File(path.clone())));
    h.run_steps(3);
    for (from, start, _) in workspace::DESTINATIONS {
        for (to, end, _) in workspace::DESTINATIONS {
            if start == end {
                continue;
            }
            workspace::navigate(h.state_mut(), from, start == "Code");
            h.run_steps(2);
            workspace::navigate(h.state_mut(), to, end == "Code");
            h.run_steps(2);
            let app = h.state();
            assert_eq!(app.workspace.page, to, "{start} to {end}");
            assert_eq!(app.open_file.as_ref(), Some(&path), "{start} to {end}");
            assert_eq!(app.reader.position.line, 2, "{start} to {end}");
            assert!(app.dirty_edits.contains(&path));
            assert_eq!(app.editor_buffers[&path], src);
        }
    }
}

#[test]
fn deep_read_preserves_ten_stops_and_a_dirty_buffer() {
    let mut h = harness();
    let a = h.state_mut();
    a.index = Some(std::sync::Arc::new(sample_index()));
    let path = "src/main.rs";
    let src = "fn run(){\n".to_owned() + &"    work();\n".repeat(20) + "}\n";
    a.editor_buffers.insert(path.into(), src.clone());
    a.dirty_edits.insert(path.into());
    a.goto_file(path.into(), Some(2), Some(Selection::File(path.into())));
    h.run_steps(3);
    for i in 3..=12 {
        h.state_mut().jump_line = Some(i);
        h.run_steps(2);
        assert_eq!(h.state().reader.position.line, i);
    }
    for i in (2..12).rev() {
        h.get_by_label("Back").click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().reader.position.line, i);
    }
    assert!(h.state().dirty_edits.contains(path));
    assert_eq!(h.state().editor_buffers[path], src);
    h.get_by_label("Forward").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().reader.position.line, 3);
}

#[test]
fn deep_read_compares_slices_and_returns_to_the_original_identifier() {
    use repowalk_core::reader::Document;
    let mut h = harness();
    let file = "src/main.rs";
    let src = "fn f(x: usize) {\n    let a = x + 1;\n    let b = x * 2;\n    emit(a, b);\n}";
    let doc = Document::parse(file, src);
    let app = h.state_mut();
    app.index = Some(Arc::new(sample_index()));
    app.show_sidebar = false;
    app.editor_buffers.insert(file.into(), src.into());
    app.select(Selection::File(file.into()));
    let select = |app: &mut App, needle: &str| {
        let at = src.find(needle).unwrap();
        app.reader.position.anchor = Some(doc.anchor(at..at));
        app.reader.position.line = doc.line(at);
    };
    select(app, "a =");
    let first = app.reader.position.anchor.clone();
    h.run_steps(4);
    for label in ["Values", "Inputs", "Keep as A for comparison"] {
        h.get_by_label(label).click_accesskit();
        h.run_steps(3);
    }
    select(h.state_mut(), "b =");
    h.run_steps(3);
    h.get_by_label("Inputs").click_accesskit();
    h.run_steps(3);
    for label in ["Shared · 1", "A only · 1", "B only · 1"] {
        assert!(h.query_by_label(label).is_some(), "{label}");
    }
    h.get_by_label("Return to A").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().reader.position.anchor, first);
    h.get_by_label("Clear A").click_accesskit();
    h.run_steps(2);
    assert!(h.query_by_label("Return to A").is_none());
}

#[test]
fn deep_read_traces_parameter_uses_across_files_and_back() {
    use repowalk_core::{model::FileEntry, parse_rust, reader::Document};
    let mut h = harness();
    let mut idx = Index::new(".");
    let caller = "fn checkout(total: usize) { pay(total); }";
    let target =
        "fn pay(amount: usize) {\n    let tax = amount * 2;\n    audit();\n    send(tax);\n}";
    let app = h.state_mut();
    for (file, text) in [("shop.rs", caller), ("pay.rs", target)] {
        let (symbols, calls, _) = parse_rust::extract(text, file);
        idx.symbols.extend(symbols);
        idx.call_sites.extend(calls);
        idx.files.push(FileEntry {
            path: file.into(),
            lang: "rust".into(),
            lines: text.lines().count(),
            mtime: 0,
            is_entrypoint: false,
        });
        app.editor_buffers.insert(file.into(), text.into());
    }
    app.index = Some(Arc::new(idx));
    app.show_sidebar = false;
    app.select(Selection::File("shop.rs".into()));
    let at = caller.rfind("total").unwrap();
    let origin = Document::parse("shop.rs", caller).anchor(at..at);
    app.reader.position.anchor = Some(origin.clone());
    app.reader.position.line = 1;
    h.run_steps(3);
    h.get_by_label("Values").click_accesskit();
    h.run_steps(3);
    h.get_by_label("Trace parameter uses").click_accesskit();
    h.run_steps(4);
    let anchor = h.state().reader.position.anchor.as_ref().unwrap();
    assert_eq!(anchor.path, "pay.rs");
    assert_eq!(anchor.range.start, target.find("amount").unwrap());
    assert!(h.query_by_label("Local slice · 3 lines").is_some());
    assert!(h.query_by_label_contains("total → pay::amount").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(4);
    assert_eq!(h.state().reader.position.anchor, Some(origin));
    assert!(h.query_by_label("Local slice · 3 lines").is_none());
}

#[test]
fn deep_read_maps_atlas_arguments_and_restores_the_call() {
    use repowalk_core::{model::FileEntry, parse_rust, reader::Document};
    let mut h = harness();
    let app = h.state_mut();
    let mut idx = Index::new(".");
    let original = include_str!("atlas/mod.rs");
    let spatial = include_str!("atlas/spatial.rs");
    for (path, text) in [("src/mod.rs", original), ("src/spatial.rs", spatial)] {
        let (symbols, calls, _) = parse_rust::extract(text, path);
        idx.symbols.extend(symbols);
        idx.call_sites.extend(calls);
        idx.files.push(FileEntry {
            path: path.into(),
            lang: "Rust".into(),
            lines: text.lines().count(),
            mtime: 0,
            is_entrypoint: false,
        });
        app.editor_buffers.insert(path.into(), text.into());
    }
    app.index = Some(Arc::new(idx));
    app.show_sidebar = false;
    app.select(Selection::File("src/mod.rs".into()));
    let d = Document::parse("src/mod.rs", original);
    let at = original.find("id, view);").unwrap();
    let origin = d.anchor(at..at);
    app.reader.position.anchor = Some(origin.clone());
    app.reader.position.line = d.line(at);
    h.run_steps(4);
    assert!(h.query_by_label("Map::follow").is_some());
    h.get_by_label("Follow argument").click_accesskit();
    h.run_steps(4);
    let arg = h.state().reader.position.anchor.as_ref().unwrap();
    assert_eq!(arg.path, "src/spatial.rs");
    assert!(spatial[arg.range.start..].starts_with("to: usize"));
    h.get_by_label("Back").click_accesskit();
    h.run_steps(4);
    assert_eq!(h.state().reader.position.anchor, Some(origin));
    h.get_by_label("What if").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Keep for comparison").is_some());
    h.get_by_label("Trail").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Decision").is_some());
    assert!(h.query_by_label("Explanation").is_some());
    h.get_by_label("Come back").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state_mut().workspace.stops().len(), 1);
}

/// Exercise the actual Code workspace without GPU presentation. Record latency
/// outside normal CI so load on the executor cannot make correctness tests flaky.
#[test]
#[ignore = "opt-in Deep Read desktop profiling"]
fn deep_read_frame_profile() {
    use repowalk_core::{model::FileEntry, parse_rust};
    use std::time::{Duration, Instant};
    let root = std::env::temp_dir().join(format!("repowalk-frames-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = "amounts.rs";
    let mut src = String::new();
    for i in 0..4000 {
        src.push_str(&format!("fn f{i}(x: usize) {{\n    if x > 1 {{\n        review_amount(x);\n    }}\n    // end\n}}\n"));
    }
    let definition = "fn review_amount(x: usize) {\n    let _ = x;\n}";
    let mut idx = Index::new(".");
    for (file, text) in [(path, src.as_str()), ("review.rs", definition)] {
        std::fs::write(root.join(file), text).unwrap();
        let (symbols, calls, _) = parse_rust::extract(text, file);
        idx.symbols.extend(symbols);
        idx.call_sites.extend(calls);
        idx.files.push(FileEntry {
            path: file.into(),
            lang: "rust".into(),
            lines: text.lines().count(),
            mtime: 0,
            is_entrypoint: false,
        });
    }
    let mut h = harness();
    let app = h.state_mut();
    app.index = Some(Arc::new(idx));
    app.repo = Some(root.clone());
    app.show_sidebar = false;
    let start = Instant::now();
    app.goto_file(path.into(), Some(3), Some(Selection::File(path.into())));
    h.step();
    let first = start.elapsed();
    assert_eq!(h.state().reader.position.line, 3);
    while h.query_by_label("Peek").is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "no indexed target"
        );
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    let ready = start.elapsed();
    let mut jumps = Vec::new();
    let mut peeks = Vec::new();
    for i in 1..=100 {
        let line = (i * 997 % 4000) * 6 + 3;
        let start = Instant::now();
        h.state_mut().jump_line = Some(line);
        h.step();
        jumps.push(start.elapsed());
        assert_eq!(h.state().reader.position.line, line);
        assert!(h.query_by_label(definition).is_none());
        let start = Instant::now();
        h.get_by_label("Peek").click_accesskit();
        h.step();
        peeks.push(start.elapsed());
        assert!(h.query_by_label(definition).is_some());
    }
    jumps.sort_unstable();
    peeks.sort_unstable();
    println!("24,000 lines · first frame {first:?} · target ready {ready:?} · 100 jumps p95 {:?} · 100 cross-file peeks p95 {:?}", jumps[94], peeks[94]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn depth_changes_keep_the_selected_expression() {
    let mut h = harness();
    let a = h.state_mut();
    a.index = Some(Arc::new(sample_index()));
    let path = "src/main.rs";
    a.editor_buffers
        .insert(path.into(), "fn run(){\n    work();\n}\n".into());
    a.goto_file(path.into(), Some(2), Some(Selection::File(path.into())));
    h.run_steps(3);
    let anchor = h.state().reader.position.anchor.clone().unwrap();
    for (from, to) in [("Develop", "Understand"), ("Understand", "Inspect")] {
        h.get_by_label(from).click();
        h.run_steps(3);
        h.get_by_label(to).click();
        h.run_steps(3);
        assert_eq!(h.state().reader.position.anchor.as_ref(), Some(&anchor));
    }
    assert!(h.query_by_label_contains("bytes ").is_some());
}

#[test]
fn deep_read_traces_return_to_caller_and_rejects_changed_buffer() {
    use repowalk_core::{model::FileEntry, parse_rust, reader::Document};
    let mut h = harness();
    let mut idx = Index::new(".");
    let caller = "fn checkout(total: usize) { let bill = pay(total); send(bill); }";
    let target = "fn pay(amount: usize) {\n    let tax = amount * 2;\n    audit();\n    tax\n}";
    let app = h.state_mut();
    for (file, text) in [("shop.rs", caller), ("pay.rs", target)] {
        let (symbols, calls, _) = parse_rust::extract(text, file);
        idx.symbols.extend(symbols);
        idx.call_sites.extend(calls);
        idx.files.push(FileEntry {
            path: file.into(),
            lang: "rust".into(),
            lines: text.lines().count(),
            mtime: 0,
            is_entrypoint: false,
        });
        app.editor_buffers.insert(file.into(), text.into());
    }
    app.index = Some(Arc::new(idx));
    app.show_sidebar = false;
    app.select(Selection::File("shop.rs".into()));
    let at = caller.rfind("total").unwrap();
    let origin = Document::parse("shop.rs", caller).anchor(at..at);
    app.reader.position.anchor = Some(origin.clone());
    app.reader.position.line = 1;
    h.run_steps(3);
    h.get_by_label("Values").click_accesskit();
    h.run_steps(3);

    h.get_by_label("Trace return inputs").click_accesskit();
    h.run_steps(4);
    let target_pos = h.state().reader.position.anchor.clone().unwrap();
    assert_eq!(target_pos.path, "pay.rs");
    h.state_mut()
        .editor_buffers
        .insert("shop.rs".into(), format!("// changed\n{caller}"));
    h.get_by_label("Trace uses in caller").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label_contains("Caller changed").is_some());
    h.state_mut()
        .editor_buffers
        .insert("shop.rs".into(), caller.into());
    h.get_by_label("Trace uses in caller").click_accesskit();
    h.run_steps(4);
    let pos = h.state().reader.position.anchor.as_ref().unwrap();
    assert_eq!(pos.path, "shop.rs");
    assert_eq!(pos.range.start, caller.find("bill").unwrap());
    assert!(h.query_by_label_contains("Direct result").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run_steps(4);
    assert_eq!(h.state().reader.position.anchor, Some(target_pos));
}

#[test]
fn inspector_keeps_a_pin_across_all_destinations() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    let path = idx.symbols[0].file.clone();
    let a = h.state_mut();
    a.adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    a.select(Selection::File(path));
    a.set_mode(Mode::Text);
    a.workspace.show_selection = true;
    h.run_steps(5);
    h.get_by_label("Pin selection").click();
    h.run_steps(3);
    for (page, name, _) in workspace::DESTINATIONS {
        workspace::navigate(h.state_mut(), page, name == "Code");
        h.run_steps(3);
        assert!(h.query_by_label("Unpin selection").is_some(), "{name}");
        assert!(h.query_by_label("Copy location").is_some(), "{name}");
        assert_eq!(h.state().workspace.page, page);
    }
}

#[test]
fn minimum_window_reaches_every_destination_by_mouse() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(760., 480.))
        .allow_missing_glyphs()
        .build_eframe(|cc| App::new(cc));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    for (page, label, _) in workspace::DESTINATIONS {
        let tab = h
            .query_all_by_label(label)
            .find(|n| n.rect().top() < 40.)
            .unwrap_or_else(|| panic!("missing {label}"));
        assert!(tab.rect().right() <= 760., "{label} clips");
        tab.click();
        h.run_steps(3);
        assert_eq!(h.state().workspace.page, page, "{label}");
        if page == Page::Explore {
            assert_eq!(
                matches!(h.state().mode, Mode::Read | Mode::Text),
                label == "Code"
            );
        }
    }
}

#[test]
fn test_priorities_keep_filters_and_location_on_back() {
    let mut h = harness();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample");
    let (idx, analysis) = repowalk_core::learn::learn(&root, &|_| {}).unwrap();
    h.state_mut()
        .adopt_repository(root, LearnedRepository::new(idx, analysis, None));
    h.run_steps(3);
    for label in ["Health", "Test priorities", "No direct test links"] {
        h.get_by_label(label).click_accesskit();
        h.run_steps(3);
    }
    h.get_by_label("main").click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().open_file.as_deref(), Some("main.rs"));
    h.get_by_label("Back").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Where should I add tests?").is_some());
    assert_eq!(h.state().health.section, 6);
}
