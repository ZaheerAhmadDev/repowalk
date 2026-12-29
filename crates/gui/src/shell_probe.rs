//! Headless probe of the real shell: drives the actual eframe app through
//! kittest (accesskit) so clicks/typing are exercised the way a user's mouse
//! and keyboard exercise them. These tests exist because the GUI can not be
//! visually verified from the agent side — they are the regression net for
//! "the button does nothing" / "the search box swallows my typing" bugs.
//!
//! Lives as a child module of `app` so it can read/write private app state.
use super::*;

use egui_kittest::{kittest::Queryable, Harness};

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

    harness
        .get_by_role_and_label(accesskit::Role::Button, "sample")
        .click();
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

    harness.get_by_label("Text").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Text,
        "Text button did not switch mode"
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

    // Mode buttons still switch with a repo loaded.
    harness.get_by_label("Graph").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Graph,
        "Graph button dead with a repo loaded"
    );
    harness.get_by_label("Text").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().mode,
        Mode::Text,
        "Text button dead with a repo loaded"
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

        harness.get_by_label("Text").click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().mode,
            Mode::Text,
            "at {w}x{h}: Text button did not switch mode"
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
        tree.contains("not set"),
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
    {
        let app = harness.state_mut();
        let mut p = app.progress.lock().unwrap();
        p.finished = true;
        p.total = 1;
        p.index = Some(std::sync::Arc::new(sample_index()));
        p.analysis = Some(std::sync::Arc::new(repowalk_core::analysis::Analysis::new()));
    }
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
    // The layout toggle is the last control in the filter row; if it is
    // on-screen, the row has not overflowed.
    assert!(
        harness.query_by_label("relayout").is_some() || harness.query_by_label("re-tree").is_some(),
        "layout/relayout control missing from graph legend:\n{tree}"
    );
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
