//! AppState, layout shell, mode toggle, keyboard, selection sync (plan §4.2-4.3).
//! Redesigned around the `theme` token system: toolbar (segmented control +
//! export menu), sidebar, central pane, status bar. OWNER: RSK-14.
use eframe::egui;
use repowalk_core::analysis::Analysis;
use repowalk_core::export::Diagram;
use repowalk_core::model::Index;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::theme;
use crate::{diagrams, flow, graph, icons, quick_open, read, sidebar, tabs, text, usage};

/// (edges, symbols, edge_calls, edge_imports) signature guarding graph rebuilds.
pub type GraphState = ((usize, usize, bool, bool), crate::graph::render::WalkGraph);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    #[default]
    Text,
    Graph,
    Flow,
    /// v2: CFG / type / module diagrams (F2, F3).
    Diagrams,
    /// v3 U2: the stitched "explain this file" reading view.
    Read,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Symbol(String),
    File(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    FanIn,
    Loc,
    Name,
}

/// What the A→B trace picker is waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TracePick {
    #[default]
    None,
    PickA,
    PickB,
}

/// Background indexing progress shared with the worker thread.
#[derive(Default)]
pub struct IndexProgress {
    pub done: usize,
    pub total: usize,
    pub finished: bool,
    pub error: Option<String>,
    /// Current learn phase (`walk` / `parse` / `resolve` / `analyze` / `cache`).
    pub phase: String,
    /// Non-fatal degradation note, e.g. analysis unavailable on a read-only repo.
    pub warning: Option<String>,
    /// Running extraction counts while learning (zero until the analyze phase).
    pub variables: usize,
    pub cfgs: usize,
    pub types: usize,
    pub uses: usize,
    pub index: Option<Arc<Index>>,
    /// The v2 analysis artifact, produced by the same `learn` pass as the index.
    pub analysis: Option<Arc<Analysis>>,
}

pub struct App {
    pub repo: Option<PathBuf>,
    pub repo_input: String,
    pub index: Option<Arc<Index>>,
    pub mode: Mode,
    pub selection: Option<Selection>,
    pub trace: Option<(String, String)>,
    pub trace_pick: TracePick,
    pub pending_trace_a: Option<String>,
    pub query: String,
    pub sort: SortBy,
    pub edge_calls: bool,
    pub edge_imports: bool,
    pub show_shortcuts: bool,
    pub show_command_palette: bool,
    pub palette_query: String,
    /// Audit fix: which row the palette keyboard cursor is on (↑↓ + ↵).
    pub palette_cursor: usize,
    /// Audit fix: a tab close that needs a "discard unsaved edits?" answer.
    pub pending_close: Option<usize>,
    /// Native folder-picker thread result (Browse…; polled every frame).
    pub folder_pick: Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>,
    /// Metrics computed once per adopted index (poll_progress), shared by
    /// the toolbar strip / Map panel / Search symbol list / Repo 101.
    pub cached_metrics: Option<Arc<repowalk_core::metrics::Metrics>>,
    pub show_open_popup: bool,
    pub search_focus: bool,
    pub search_regex: bool,
    pub list_cursor: usize,
    pub open_file: Option<String>,
    pub jump_line: Option<usize>,
    pub dirty_edits: std::collections::HashSet<String>,
    pub editor_buffers: std::collections::HashMap<String, String>,
    pub error: Option<String>,
    pub progress: Arc<Mutex<IndexProgress>>,
    pub pending_screenshot: Option<(u64, PathBuf)>,
    pub status: String,
    /// B5-04: open documents for the VS Code tab strip, and which is active.
    pub tabs: Vec<crate::tabs::TabView>,
    pub active_tab: usize,
    /// B5-04: Ctrl+P quick-open overlay state.
    pub show_quick_open: bool,
    pub quick_open_query: String,
    /// U3: quick open matches with a regex instead of a literal substring.
    pub quick_open_regex: bool,
    /// B5-04: Ctrl+B hides the sidebar; the activity bar itself stays.
    pub show_sidebar: bool,
    pub graph_state: Option<GraphState>,
    pub flow: crate::flow::FlowState,
    /// v2 analysis artifact; `None` until the first `learn` completes.
    pub analysis: Option<Arc<Analysis>>,
    pub sidebar_tab: sidebar::Tab,
    pub usage: usage::UsageState,
    pub diagrams: diagrams::DiagramsState,
    /// Dark (default) or light palette, switchable at runtime (DSN-2 / F13).
    pub theme_mode: theme::ThemeMode,
    /// Text-mode FILES tree dock: default docked left (VS Code side panel;
    /// the sidebar Explorer stays untouched), drag its header to pull it out.
    pub files_dock: text::FilesDock,
    /// The floating FILES panel's current screen position (undock target).
    pub files_float_pos: Option<egui::Pos2>,
    /// U1: recently opened repositories, newest first (Open dialog list).
    pub recent_repos: Vec<String>,
    /// U1: last observed graph layout, persisted on exit.
    pub graph_layout: crate::graph::filter::GraphLayout,
    /// U1: session restored from eframe storage; the tab-related half is
    /// applied once the background index lands (tabs reference indexed files).
    restore: Option<Session>,
    /// U3: a node id the graph should centre on next frame (search → graph).
    pub pending_graph_focus: Option<String>,
}

/// U1: the small slice of app state that survives a restart. Kept separate
/// from [`App`] so only the durable fields (not the live index, buffers, or
/// transient overlays) are serialized.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Session {
    /// The repository last opened, so a bare launch resumes it.
    pub repo: Option<String>,
    /// Recently opened repositories, newest first (max [`RECENT_LIMIT`]).
    #[serde(default)]
    pub recent_repos: Vec<String>,
    pub theme: theme::ThemeMode,
    pub show_sidebar: bool,
    pub tabs: Vec<tabs::TabView>,
    pub active_tab: usize,
    pub mode: Mode,
    pub sidebar_tab: sidebar::Tab,
    /// U1: the graph view's force/layered choice survives a restart.
    #[serde(default)]
    pub graph_layout: crate::graph::filter::GraphLayout,
    /// U1: comfortable (default) or compact spacing.
    #[serde(default)]
    pub density: theme::Density,
}

/// How many recent repositories the Open dialog remembers.
pub const RECENT_LIMIT: usize = 8;

impl Default for Session {
    fn default() -> Self {
        Self {
            repo: None,
            recent_repos: Vec::new(),
            theme: theme::ThemeMode::Dark,
            show_sidebar: true,
            tabs: vec![tabs::TabView::default()],
            active_tab: 0,
            mode: Mode::Text,
            sidebar_tab: sidebar::Tab::default(),
            graph_layout: crate::graph::filter::GraphLayout::default(),
            density: theme::Density::default(),
        }
    }
}

impl Session {
    /// The tab-related half of a restore, applied after indexing completes.
    fn restore_tabs_into(&self, app: &mut App) {
        if self.tabs.is_empty() {
            return;
        }
        app.tabs = self.tabs.clone();
        app.active_tab = self.active_tab.min(app.tabs.len() - 1);
        app.mode = self.mode;
        app.sidebar_tab = self.sidebar_tab;
        if let Some(file) = app.tabs[app.active_tab].file.clone() {
            app.open_file_with(file, None);
        }
    }
}

/// eframe storage key for the persisted [`Session`].
const SESSION_KEY: &str = "repowalk_session";

/// The egui context handle used by the indexing thread to request repaints.
static APP_CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let _ = APP_CTX.set(cc.egui_ctx.clone());

        // U1: restore the durable session (theme, last repo, tabs, sidebar).
        let session = cc
            .storage
            .and_then(|s| eframe::get_value::<Session>(s, SESSION_KEY))
            .unwrap_or_default();
        theme::set_density(session.density);
        theme::apply_theme(&cc.egui_ctx, session.theme);
        // Seed the graph view's remembered state so the first Graph visit uses
        // the layout the reader left behind (render::load_state reads this).
        crate::graph::render::save_state(
            &cc.egui_ctx,
            crate::graph::filter::GraphUiState {
                layout: session.graph_layout,
                ..Default::default()
            },
        );

        // A repo passed on the command line wins; otherwise resume the last
        // one if it still exists. Tabs are only restored for that same repo,
        // so opening a different repo never resurrects stale documents.
        let cli_repo = std::env::args().nth(1).map(PathBuf::from);
        let repo = cli_repo.or_else(|| {
            session
                .repo
                .as_ref()
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
        });
        let same_repo = repo
            .as_ref()
            .map(|p| Some(p.to_string_lossy().to_string()) == session.repo)
            .unwrap_or(false);
        let restore = if same_repo {
            Some(session.clone())
        } else {
            None
        };

        let mut app = App {
            repo: None,
            repo_input: repo
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            index: None,
            mode: Mode::Text,
            selection: None,
            trace: None,
            trace_pick: TracePick::None,
            pending_trace_a: None,
            query: String::new(),
            sort: SortBy::FanIn,
            edge_calls: true,
            edge_imports: true,
            show_shortcuts: false,
            show_command_palette: false,
            palette_query: String::new(),
            palette_cursor: 0,
            pending_close: None,
            folder_pick: None,
            cached_metrics: None,
            show_open_popup: false,
            search_focus: false,
            search_regex: false,
            list_cursor: 0,
            open_file: None,
            jump_line: None,
            dirty_edits: Default::default(),
            editor_buffers: Default::default(),
            error: None,
            progress: Arc::new(Mutex::new(IndexProgress::default())),
            pending_screenshot: None,
            status: String::new(),
            tabs: vec![crate::tabs::TabView::default()],
            active_tab: 0,
            show_quick_open: false,
            quick_open_query: String::new(),
            quick_open_regex: false,
            show_sidebar: session.show_sidebar,
            graph_state: None,
            flow: Default::default(),
            analysis: None,
            sidebar_tab: sidebar::Tab::default(),
            usage: Default::default(),
            diagrams: Default::default(),
            theme_mode: session.theme,
            files_dock: text::FilesDock::default(),
            files_float_pos: None,
            recent_repos: session.recent_repos.clone(),
            graph_layout: session.graph_layout,
            restore,
            pending_graph_focus: None,
        };
        if let Some(repo) = repo {
            app.start_indexing(repo);
        }
        app
    }

    /// U1: push `repo` to the front of the recent list (deduped, capped).
    fn remember_recent(&mut self, repo: &std::path::Path) {
        let s = repo.to_string_lossy().to_string();
        self.recent_repos.retain(|r| r != &s);
        self.recent_repos.insert(0, s);
        self.recent_repos.truncate(RECENT_LIMIT);
    }

    /// Kick off a background indexing run (plan §3.1: progress overlay).
    pub fn start_indexing(&mut self, repo: PathBuf) {
        let progress = Arc::new(Mutex::new(IndexProgress::default()));
        let shared = Arc::clone(&progress);
        let ctx = APP_CTX.get().cloned();
        self.repo = Some(repo.clone());
        self.remember_recent(&repo);
        self.error = None;
        self.selection = None;
        self.trace = None;
        self.trace_pick = TracePick::None;
        self.pending_trace_a = None;
        self.jump_line = None;
        self.list_cursor = 0;
        self.search_focus = false;
        self.pending_close = None;
        self.editor_buffers.clear();
        self.dirty_edits.clear();
        self.open_file = None;
        self.tabs = vec![crate::tabs::TabView::default()];
        self.active_tab = 0;
        self.show_quick_open = false;
        self.quick_open_query.clear();
        self.graph_state = None;
        self.pending_graph_focus = None;
        self.flow = Default::default();
        self.analysis = None;
        self.status = "learning…".to_string();
        std::thread::spawn(move || {
            // F1: `learn` walks, parses, resolves and analyzes in one pass, then
            // caches both artifacts. The phases are surfaced so "open a codebase"
            // also says what the app is doing, and how far it has got.
            let notify = |p: repowalk_core::learn::LearnProgress| {
                if let Ok(mut s) = shared.lock() {
                    s.phase = p.phase.to_string();
                    s.done = p.done;
                    s.total = p.total;
                    s.variables = p.variables;
                    s.cfgs = p.cfgs;
                    s.types = p.types;
                    s.uses = p.uses;
                }
                if let Some(ctx) = &ctx {
                    ctx.request_repaint();
                }
            };
            let mut warning = None;
            let result = match repowalk_core::learn::learn(&repo, &notify) {
                Ok(pair) => Ok(pair),
                Err(e) => {
                    // `learn` persists its caches, so a read-only repo (or a full
                    // disk) would otherwise fail to open at all. Fall back to the
                    // index-only path and say what degraded instead of refusing.
                    match repowalk_core::pipeline::build_index(&repo, &|_: usize| {}) {
                        Ok(idx) => {
                            warning = Some(format!(
                                "analysis unavailable ({e:#}) — showing the index only"
                            ));
                            Ok((idx, Analysis::new()))
                        }
                        Err(_) => Err(e),
                    }
                }
            };
            let mut p = shared.lock().unwrap();
            p.finished = true;
            p.warning = warning;
            match result {
                Ok((idx, analysis)) => {
                    p.total = idx.files.len();
                    p.index = Some(Arc::new(idx));
                    p.analysis = Some(Arc::new(analysis));
                }
                Err(e) => p.error = Some(format!("{e:#}")),
            }
            if let Some(ctx) = &ctx {
                ctx.request_repaint();
            }
        });
        self.progress = progress;
    }

    /// Poll the background worker; adopt the index when it lands.
    /// Open the OS directory picker on a worker thread; the result lands in
    /// `folder_pick` and is adopted next update. The dialog must not block
    /// the UI thread (egui repaints while it is open — the window stays
    /// interactive), and rfd's sync dialog is a blocking call.
    pub fn browse_folder(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // rfd's sync pick_folder blocks — that's why it lives on its own
            // thread and reports back over a channel.
            let picked = rfd::FileDialog::new()
                .set_title("Open a codebase folder")
                .pick_folder()
                .map(|p| p.to_path_buf());
            let _ = tx.send(picked);
        });
        self.folder_pick = Some(rx);
    }

    /// Adopt a finished folder-pick: start learning the chosen directory.
    fn adopt_folder_pick(&mut self) {
        if let Some(rx) = &self.folder_pick {
            if let Ok(Some(dir)) = rx.try_recv() {
                self.folder_pick = None;
                if dir.as_os_str().is_empty() {
                    // Cancelled.
                } else {
                    self.repo_input = dir.to_string_lossy().to_string();
                    self.start_indexing(dir);
                }
            }
        }
    }

    pub fn poll_progress(&mut self) {
        // U1: a restored session is applied after the progress lock is released
        // (applying it borrows all of `self`, which the guard would forbid).
        let mut pending_restore: Option<Session> = None;
        {
            let mut p = self.progress.lock().unwrap();
            if p.finished {
                let mut learned: Option<usize> = None;
                if let Some(idx) = p.index.take() {
                    learned = Some(idx.files.len());
                    // Compute the repo metrics ONCE per index (Tarjan SCC + p99
                    // sorts over the whole graph is not a per-frame cost): the
                    // toolbar strip, Map panel and Search symbol list used to
                    // each recompute it every repaint of the sidebar.
                    self.cached_metrics = Some(Arc::new(repowalk_core::metrics::compute(&idx)));
                    self.index = Some(idx);
                    // Land on Repo 101 once a fresh learn completes: its "where to
                    // start" census is the answer to the first question a new user
                    // has, and the empty editor is not.
                    self.sidebar_tab = sidebar::Tab::Onboard;
                    // U1: re-open the tabs that were live when the app last
                    // exited (the index is now ready to resolve them).
                    pending_restore = self.restore.take();
                }
                if let Some(a) = p.analysis.take() {
                    self.status = match learned {
                        Some(files) => format!(
                            "learned {files} files · {} variables · {} cfgs · {} types",
                            a.variables.len(),
                            a.cfgs.len(),
                            a.types.len()
                        ),
                        None => format!("analysis ready: {} variables", a.variables.len()),
                    };
                    self.analysis = Some(a);
                } else if let Some(files) = learned {
                    self.status = format!("learned {files} files");
                }
                if let Some(w) = p.warning.take() {
                    self.status = w;
                }
                if let Some(e) = p.error.take() {
                    self.error = Some(e);
                    self.status.clear();
                }
                p.finished = false;
            }
        }
        if let Some(session) = pending_restore {
            let same_repo = self
                .repo
                .as_ref()
                .map(|p| Some(p.to_string_lossy().to_string()) == session.repo)
                .unwrap_or(false);
            if same_repo {
                session.restore_tabs_into(self);
            }
        }
    }

    /// One selection drives every pane (plan §4.2). File selections also open
    /// or activate a document tab (the VS Code-shell behaviour).
    pub fn select(&mut self, sel: Selection) {
        match &sel {
            Selection::File(path) => {
                self.open_in_tabs(path.clone());
                self.open_file_with(path.clone(), None);
            }
            Selection::Symbol(id) => {
                if let Some(idx) = &self.index {
                    if let Some(sym) = idx.symbols.iter().find(|s| s.id == *id) {
                        let file = sym.file.clone();
                        let line = sym.start_line;
                        self.open_in_tabs(file.clone());
                        self.open_file_with(file, Some(line));
                    }
                }
            }
        }
        self.selection = Some(sel);
    }

    /// Adopt the shared selection WITHOUT leaving the reading view: used by
    /// graph/flow/diagrams canvas clicks, where the highlight inside the
    /// view is the visible effect. A plain `select` here used to yank the
    /// reader out of graph mode by reusing the repo tab as a text tab, and
    /// the highlighted neighbourhood could only be seen after manually
    /// switching back.
    pub fn select_in_view(&mut self, sel: Selection) {
        match &sel {
            Selection::File(path) => {
                // Background-load the file so a later switch to Text (or a
                // sidebar open of the same file) finds it instantly.
                self.open_file_with(path.clone(), None);
            }
            Selection::Symbol(id) => {
                if let Some(sym) = self
                    .index
                    .as_ref()
                    .and_then(|idx| idx.symbols.iter().find(|s| s.id == *id))
                {
                    self.open_file_with(sym.file.clone(), Some(sym.start_line));
                }
            }
        }
        self.selection = Some(sel);
    }

    /// U3: adopt `sel` and centre the graph on its node. Search hits and the
    /// palette call this; `graph::render` consumes [`Self::pending_graph_focus`]
    /// on the next frame (after the layout has placed the nodes).
    pub fn focus_in_graph(&mut self, sel: Selection) {
        let node = match &sel {
            Selection::Symbol(id) => id.clone(),
            Selection::File(path) => format!("file:{path}"),
        };
        self.selection = Some(sel);
        self.set_mode(Mode::Graph);
        self.pending_graph_focus = Some(node);
    }

    /// U3: show the selected symbol's call sites. The References panel already
    /// owns the resolved / name-only split (the CLI `refs` contract), so the
    /// search verb routes there instead of duplicating it.
    pub fn show_call_sites(&mut self, id: &str) {
        self.select(Selection::Symbol(id.to_string()));
        self.usage.tab = usage::UsageTab::Refs;
        self.usage.show_calls = true;
        self.sidebar_tab = sidebar::Tab::Usage;
        self.show_sidebar = true;
    }

    /// Open a file at `line` in the editor from any sidebar panel while
    /// keeping the shell a single truth: the navigation opens or activates a
    /// document tab (tab strip + breadcrumbs follow the editor) and may
    /// adopt `sel` as the shared selection. Health / references / variables /
    /// Repo-101 rows used to call `open_file_with` directly, so the tab strip
    /// kept showing the previous file and clicking that tab silently
    /// reverted the editor.
    pub fn goto_file(&mut self, path: String, line: Option<usize>, sel: Option<Selection>) {
        self.open_in_tabs(path.clone());
        self.open_file_with(path, line);
        if let Some(sel) = sel {
            self.selection = Some(sel);
        }
    }

    /// Schedule a tab close; a tab with unsaved edits must survive the trip,
    /// so it waits for a "discard unsaved edits?" answer instead of closing
    /// (Ctrl+W and the tab-strip close affordance both go through here).
    pub fn request_close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        let dirty = self.tabs[idx]
            .file
            .as_deref()
            .is_some_and(|f| self.dirty_edits.contains(f));
        if dirty {
            self.pending_close = Some(idx);
        } else {
            self.close_tab(idx);
        }
    }

    /// Change the reading mode of the active document. Every mode switch (the
    /// toolbar segments, the Tab/g keys, the palette) goes through here so the
    /// tab strip and the mode stay one truth.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.mode = mode;
            if mode == Mode::Diagrams {
                tab.diagrams = self.diagrams.tab;
            }
        }
        self.jump_line = None;
    }

    pub fn open_file_with(&mut self, path: String, line: Option<usize>) {
        // Load whenever the buffer is missing. This used to also require
        // `open_file != path`, but `activate_tab` (called by `open_in_tabs`
        // just before this) already points `open_file` at the file — so the
        // guard skipped the read and the editor showed its empty hint while
        // the tab claimed the file was open.
        if !self.editor_buffers.contains_key(&path) {
            if let Some(repo) = &self.repo {
                match std::fs::read_to_string(repo.join(&path)) {
                    Ok(text) => {
                        self.editor_buffers.insert(path.clone(), text);
                    }
                    Err(e) => {
                        self.error = Some(format!("cannot open {path}: {e}"));
                        return;
                    }
                }
            }
        }
        self.open_file = Some(path);
        self.jump_line = line;
    }

    /// Ctrl+S: write the edited buffer back to disk.
    pub fn save_open_file(&mut self) {
        let Some(path) = self.open_file.clone() else {
            return;
        };
        let Some(repo) = &self.repo else {
            return;
        };
        let Some(text) = self.editor_buffers.get(&path).cloned() else {
            return;
        };
        match std::fs::write(repo.join(&path), text) {
            Ok(()) => {
                self.dirty_edits.remove(&path);
                self.status = format!("saved {path}");
            }
            Err(e) => self.error = Some(format!("cannot save {path}: {e}")),
        }
    }

    pub fn clear_transient(&mut self) {
        self.selection = None;
        self.trace = None;
        self.trace_pick = TracePick::None;
        self.jump_line = None;
    }

    pub fn module_of(path: &str) -> String {
        path.rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_else(|| "(root)".to_string())
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let (
            tab,
            slash,
            esc,
            question,
            g,
            enter,
            j,
            k,
            ctrl_s,
            ctrl_k,
            ctrl_t,
            ctrl_p,
            ctrl_b,
            ctrl_w,
            ctrl_tab,
            ctrl_e,
        ) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Tab) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::Slash) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Questionmark)
                    && !(i.modifiers.ctrl || i.modifiers.alt || i.modifiers.command),
                i.key_pressed(egui::Key::G) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::J) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::K) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::S) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::K) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::T) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::P) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::B) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::W) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::Tab) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::E) && i.modifiers.ctrl && !i.modifiers.shift,
            )
        });
        // When a text field holds focus, the vim-ish bare keys (`g`, Tab,
        // Enter, j/k, /, ?) belong to the character the user is typing —
        // without this gate every `g` in the editor flipped the pane to
        // Graph. Ctrl-combos keep working while editing.
        let editing = ctx.egui_wants_keyboard_input();
        if self.show_command_palette {
            // While the palette is open, only Esc / Ctrl+K apply globally.
            if esc || ctrl_k {
                self.show_command_palette = false;
                self.palette_query.clear();
            }
            return;
        }
        if ctrl_k {
            self.show_command_palette = true;
            self.show_quick_open = false; // one overlay at a time
            self.palette_query.clear();
            return;
        }
        if ctrl_t {
            self.theme_mode = match self.theme_mode {
                theme::ThemeMode::Dark => theme::ThemeMode::Light,
                theme::ThemeMode::Light => theme::ThemeMode::Dark,
            };
            theme::apply_theme(ctx, self.theme_mode);
        }
        if self.show_quick_open {
            // The overlay owns the keyboard; Esc/Ctrl+P close (Enter is read
            // inside the overlay itself, where the matches live).
            if esc || ctrl_p {
                self.show_quick_open = false;
                self.quick_open_query.clear();
            }
            return;
        }
        if ctrl_p {
            self.show_quick_open = true;
            self.quick_open_query.clear();
            return;
        }
        if ctrl_b {
            self.show_sidebar = !self.show_sidebar;
        }
        if ctrl_w {
            self.request_close_tab(self.active_tab);
        }
        if ctrl_tab && self.tabs.len() > 1 {
            let next = (self.active_tab + 1) % self.tabs.len();
            self.activate_tab(next);
        }
        if tab && !editing {
            self.set_mode(match self.mode {
                Mode::Text => Mode::Graph,
                Mode::Graph => Mode::Flow,
                Mode::Flow => Mode::Diagrams,
                Mode::Diagrams => Mode::Read,
                Mode::Read => Mode::Text,
            });
        }
        if slash && !editing {
            // Raise the Search panel like the palette's sibling action does:
            // the focus flag was otherwise consumed only when the panel
            // happened to be rendered later, i.e. `/` did nothing visible.
            self.sidebar_tab = sidebar::Tab::Search;
            self.show_sidebar = true;
            self.search_focus = true;
        }
        if esc {
            self.pending_graph_focus = None;
            self.clear_transient();
            self.show_shortcuts = false;
            self.show_open_popup = false;
        }
        if question && !editing {
            self.show_shortcuts = !self.show_shortcuts;
        }
        if g && !editing {
            self.set_mode(Mode::Graph);
        }
        if ctrl_s {
            self.save_open_file();
        }
        if ctrl_e && !editing {
            // U2: open the reading view for the current document. It falls back
            // to the selection when no file buffer is open yet.
            self.set_mode(Mode::Read);
        }
        if j && !editing {
            self.list_cursor = self.list_cursor.saturating_add(1);
        }
        if k && !editing {
            self.list_cursor = self.list_cursor.saturating_sub(1);
        }
        if enter && !editing {
            let cursor = self.list_cursor;
            if self.mode == Mode::Text {
                let items = self.sidebar_list_entries();
                if let Some(sel) = items.get(cursor) {
                    self.select(sel.clone());
                }
            }
        }
    }

    /// Entries the j/k/Enter cursor walks, in sidebar display order.
    fn sidebar_list_entries(&self) -> Vec<Selection> {
        let Some(idx) = &self.index else {
            return Vec::new();
        };
        // While a search query is live, the j/k/Enter cursor walks THE
        // RESULT LIST — the one the panel draws — not "tour files, then
        // hits"; cursor 0 used to select tour[0] no matter what you typed,
        // and file-path hits were pushed as symbol ids that never opened.
        if !self.query.trim().is_empty() {
            return sidebar::search::find(idx, &self.query, self.search_regex)
                .0
                .into_iter()
                .map(|h| {
                    if h.line == 0 {
                        Selection::File(h.path)
                    } else {
                        Selection::Symbol(h.target)
                    }
                })
                .collect();
        }
        let mut entries: Vec<Selection> = repowalk_core::tour::tour(idx, 20)
            .into_iter()
            .map(|t| Selection::File(t.path))
            .collect();
        entries.extend(
            idx.symbols
                .iter()
                .take(30)
                .map(|s| Selection::Symbol(s.id.clone())),
        );
        entries
    }

    /// Dev helper: with `REPOWALK_AUTOSHOT=/path.png` set, capture the REAL
    /// window once the index has landed. Lets the agent look at what the user
    /// actually sees (headless probes can't show layout/paint problems).
    /// `REPOWALK_AUTOSHOT_MODE=text|graph|flow|diagrams` and
    /// `REPOWALK_AUTOSHOT_FILE=<repo-relative path>` select what to show,
    /// `REPOWALK_AUTOSHOT_DELAY=<frames>` waits for animations (the graph's
    /// force layout starts wide and only fits after a few frames).
    fn maybe_autoshot(&mut self, ctx: &egui::Context) {
        static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        static SETUP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        static FRAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        if DONE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let Ok(path) = std::env::var("REPOWALK_AUTOSHOT") else {
            return;
        };
        if self.index.is_none() {
            return;
        }
        if !SETUP.swap(true, std::sync::atomic::Ordering::Relaxed) {
            // Select the file FIRST: `select` opens it in a Text tab and
            // activates that tab, which would otherwise clobber a mode set
            // beforehand — the capture then showed the editor while claiming
            // to be the graph.
            if let Ok(file) = std::env::var("REPOWALK_AUTOSHOT_FILE") {
                self.select(Selection::File(file));
            }
            if let Ok(mode) = std::env::var("REPOWALK_AUTOSHOT_MODE") {
                let mode = match mode.as_str() {
                    "graph" => Some(Mode::Graph),
                    "flow" => Some(Mode::Flow),
                    "diagrams" => Some(Mode::Diagrams),
                    "read" => Some(Mode::Read),
                    "text" => Some(Mode::Text),
                    _ => None,
                };
                if let Some(mode) = mode {
                    self.set_mode(mode);
                }
            }
            // `REPOWALK_AUTOSHOT_LAYOUT=force|layered` picks the graph layout
            // (it lives in egui temp memory, not `App`, so it is set through
            // the graph module's own state store).
            {
                let mut state = crate::graph::render::load_state(ctx);
                if let Ok(layout) = std::env::var("REPOWALK_AUTOSHOT_LAYOUT") {
                    if let Some(picked) = match layout.as_str() {
                        "layered" => Some(crate::graph::filter::GraphLayout::Layered),
                        "force" => Some(crate::graph::filter::GraphLayout::Force),
                        _ => None,
                    } {
                        state.layout = picked;
                    }
                }
                if let Ok(query) = std::env::var("REPOWALK_AUTOSHOT_SEARCH") {
                    state.search = query;
                }
                if let Ok(path) = std::env::var("REPOWALK_AUTOSHOT_PATH") {
                    state.path = path;
                }
                if let Ok(kind) = std::env::var("REPOWALK_AUTOSHOT_KIND") {
                    state.symbol_kind = match kind.as_str() {
                        "function" => Some(repowalk_core::model::SymbolKind::Function),
                        "method" => Some(repowalk_core::model::SymbolKind::Method),
                        "struct" => Some(repowalk_core::model::SymbolKind::Struct),
                        "class" => Some(repowalk_core::model::SymbolKind::Class),
                        _ => None,
                    };
                }
                crate::graph::render::save_state(ctx, state);
            }
            if let Ok(which) = std::env::var("REPOWALK_AUTOSHOT_EXPORT") {
                match which.as_str() {
                    "png" => self.export_diagram(Diagram::CallGraph, "png", "png"),
                    "svg" => self.export_diagram(Diagram::CallGraph, "svg", "svg"),
                    "modules-png" => self.export_diagram(Diagram::Modules, "png", "png"),
                    _ => {}
                }
            }
        }
        let delay = std::env::var("REPOWALK_AUTOSHOT_DELAY")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(120);
        let frame = FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if frame < delay {
            ctx.request_repaint();
            return;
        }
        DONE.store(true, std::sync::atomic::Ordering::Relaxed);
        self.pending_screenshot = Some((0, PathBuf::from(path)));
        crate::export::png::request_screenshot(ctx, 0);
    }

    /// Drain `Event::Screenshot` for a pending export and write the PNG (RSK-23).
    fn consume_screenshot_event(&mut self, ctx: &egui::Context) {
        let Some((tag, path)) = &self.pending_screenshot else {
            return;
        };
        let tag = *tag;
        let path = path.clone();
        let found = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot {
                    image, user_data, ..
                } => {
                    let tag_ok = user_data
                        .data
                        .as_ref()
                        .and_then(|d| d.downcast_ref::<u64>())
                        .is_some_and(|t| *t == tag);
                    tag_ok.then(|| Arc::clone(image))
                }
                _ => None,
            })
        });
        if let Some(image) = found {
            self.pending_screenshot = None;
            match crate::export::png::save_png(&image, &path) {
                Ok(()) => self.status = format!("saved {}", path.display()),
                Err(e) => self.error = Some(format!("png export failed: {e}")),
            }
        }
    }

    /// PNG export entry (RSK-23): request a viewport screenshot tagged for us.
    pub fn export_png(&mut self, ctx: &egui::Context) {
        let Some(repo) = self.repo.clone() else {
            self.error = Some("open a repository first".to_string());
            return;
        };
        static TAG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let tag = TAG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.pending_screenshot = Some((tag, repo.join("repowalk-graph.png")));
        crate::export::png::request_screenshot(ctx, tag);
    }

    /// Markdown export entry (RSK-22): tour + health next to the repo.
    pub fn export_markdown(&mut self) {
        let Some(idx) = self.index.clone() else {
            self.error = Some("open a repository first".to_string());
            return;
        };
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let path = repo.join("repowalk-report.md");
        let mut md = crate::export::markdown::tour_markdown(&idx);
        md.push('\n');
        md.push_str(&crate::export::markdown::health_markdown(&idx));
        match std::fs::write(&path, md) {
            Ok(()) => self.status = format!("saved {}", path.display()),
            Err(e) => self.error = Some(format!("markdown export failed: {e}")),
        }
    }

    /// The index + analysis the v2 emitters need, or a status message saying
    /// what is missing. Both are produced by one `learn` pass, so they appear
    /// together — but keep the guard honest in case a repo opened index-only.
    fn export_inputs(&mut self) -> Option<(Arc<Index>, Arc<Analysis>, std::path::PathBuf)> {
        let (Some(idx), Some(analysis)) = (self.index.clone(), self.analysis.clone()) else {
            self.error = Some(if self.index.is_none() {
                "open a repository first".to_string()
            } else {
                "no analysis yet — re-open the repository".to_string()
            });
            return None;
        };
        let Some(repo) = self.repo.clone() else {
            self.error = Some("open a repository first".to_string());
            return None;
        };
        Some((idx, analysis, repo))
    }

    /// v2 architecture report (F8): the exact Markdown the CLI `report` prints,
    /// written next to the repo. Same core emitter, so the two cannot drift.
    pub fn export_architecture_report(&mut self) {
        let Some((idx, analysis, repo)) = self.export_inputs() else {
            return;
        };
        let md = repowalk_core::export::markdown_report(&idx, &analysis);
        let path = repo.join("repowalk-architecture.md");
        match std::fs::write(&path, md) {
            Ok(()) => self.status = format!("saved {}", path.display()),
            Err(e) => self.error = Some(format!("report export failed: {e}")),
        }
    }

    fn diagram_stem(diagram: &Diagram) -> &'static str {
        match diagram {
            Diagram::CallGraph => "callgraph",
            Diagram::Types => "types",
            Diagram::Cfg { .. } => "cfg",
            Diagram::Modules => "modules",
            Diagram::Directory { .. } => "directory",
        }
    }

    /// One v2 diagram (F8) as Mermaid / DOT / SVG / PNG — the same pure emitters the
    /// CLI `graph` uses. `ext` is the file extension, `format` the emitter key.
    pub fn export_diagram(&mut self, diagram: Diagram, format: &str, ext: &str) {
        let Some((idx, analysis, repo)) = self.export_inputs() else {
            return;
        };
        if format == "png" {
            let bytes = repowalk_core::export::png(&idx, &analysis, &diagram);
            let name = Self::diagram_stem(&diagram);
            let path = repo.join(format!("repowalk-{name}.{ext}"));
            match std::fs::write(&path, bytes) {
                Ok(()) => self.status = format!("saved {}", path.display()),
                Err(e) => self.error = Some(format!("diagram export failed: {e}")),
            }
            return;
        }
        let text = match format {
            "mermaid" => repowalk_core::export::mermaid(&idx, &analysis, &diagram),
            "dot" => repowalk_core::export::dot(&idx, &analysis, &diagram),
            _ => repowalk_core::export::svg(&idx, &analysis, &diagram),
        };
        let name = Self::diagram_stem(&diagram);
        let path = repo.join(format!("repowalk-{name}.{ext}"));
        match std::fs::write(&path, text) {
            Ok(()) => self.status = format!("saved {}", path.display()),
            Err(e) => self.error = Some(format!("diagram export failed: {e}")),
        }
    }

    // ── Shell chrome ────────────────────────────────────────────────────────

    /// Top toolbar: segmented mode control, open-repo button, export menu,
    /// metrics strip. Recognition-over-recall: shortcuts shown in tooltips.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::space_3();

            // Segmented mode control (Fitts: adjacent large targets).
            let text_active = self.mode == Mode::Text;
            let graph_active = self.mode == Mode::Graph;
            let flow_active = self.mode == Mode::Flow;
            let diagrams_active = self.mode == Mode::Diagrams;
            let read_active = self.mode == Mode::Read;
            if mode_segment(ui, "Text", "Tab", text_active).clicked() {
                self.set_mode(Mode::Text);
            }
            if mode_segment(ui, "Graph", "Tab", graph_active).clicked() {
                self.set_mode(Mode::Graph);
            }
            if mode_segment(ui, "Flow", "Tab", flow_active).clicked() {
                self.set_mode(Mode::Flow);
            }
            if mode_segment(ui, "Diagrams", "Tab", diagrams_active).clicked() {
                self.set_mode(Mode::Diagrams);
            }
            if mode_segment(ui, "Read", "Ctrl+E", read_active).clicked() {
                self.set_mode(Mode::Read);
            }

            ui.separator();

            // Icon buttons, VS Code style: an icon + a tooltip that names the
            // action and its shortcut (recognition over recall).
            if ui
                .add(egui::Button::new(
                    crate::icons::glyph(crate::icons::OPEN, 15.0).color(theme::text_secondary()),
                ))
                .on_hover_text("Open repository — pick a folder, or paste a path in the dialog")
                .clicked()
            {
                // Unify with the palette: both open the same "Open repository"
                // dialog (typed path + OS browse), so the verb and the flow
                // never diverge between surfaces.
                self.show_open_popup = true;
            }
            if ui
                .add(egui::Button::new(
                    crate::icons::glyph(crate::icons::SEARCH, 15.0).color(theme::text_secondary()),
                ))
                .on_hover_text("Quick open a file (Ctrl+P)")
                .clicked()
            {
                self.show_quick_open = true;
                self.quick_open_query.clear();
            }
            if ui
                .add(egui::Button::new(
                    crate::icons::glyph(crate::icons::EXPORT_ICON, 15.0)
                        .color(theme::text_secondary()),
                ))
                .on_hover_text("Command palette (Ctrl+K)")
                .clicked()
            {
                self.show_command_palette = true;
                self.palette_query.clear();
            }

            ui.separator();

            // Menus get icon labels with tooltips (one font per text widget,
            // so the chevron lives in the tooltip, not the glyph run).
            let export = ui.menu_button(
                crate::icons::glyph(crate::icons::EXPORT_ICON, 15.0).color(theme::text_secondary()),
                |ui| {
                    if ui.button("Window to PNG").clicked() {
                        self.export_png(ui.ctx());
                        ui.close();
                    }
                    if ui.button("Tour + health to Markdown").clicked() {
                        self.export_markdown();
                        ui.close();
                    }
                    if ui.button("Architecture report to Markdown").clicked() {
                        self.export_architecture_report();
                        ui.close();
                    }
                    ui.separator();
                    // v2 diagrams: the same core emitters `repowalk graph` uses, so
                    // the file the GUI writes and the file the CLI prints are equal.
                    ui.menu_button("Diagrams to Mermaid (.mmd)", |ui| {
                        if ui.button("Call graph").clicked() {
                            self.export_diagram(Diagram::CallGraph, "mermaid", "mmd");
                            ui.close();
                        }
                        if ui.button("Types").clicked() {
                            self.export_diagram(Diagram::Types, "mermaid", "mmd");
                            ui.close();
                        }
                        if ui.button("Modules").clicked() {
                            self.export_diagram(Diagram::Modules, "mermaid", "mmd");
                            ui.close();
                        }
                        if ui.button("Directory tree").clicked() {
                            self.export_diagram(
                                Diagram::Directory { imports: false },
                                "mermaid",
                                "mmd",
                            );
                            ui.close();
                        }
                    });
                    ui.menu_button("Diagrams to Graphviz DOT (.dot)", |ui| {
                        if ui.button("Call graph").clicked() {
                            self.export_diagram(Diagram::CallGraph, "dot", "dot");
                            ui.close();
                        }
                        if ui.button("Types").clicked() {
                            self.export_diagram(Diagram::Types, "dot", "dot");
                            ui.close();
                        }
                        if ui.button("Modules").clicked() {
                            self.export_diagram(Diagram::Modules, "dot", "dot");
                            ui.close();
                        }
                        if ui.button("Directory tree").clicked() {
                            self.export_diagram(
                                Diagram::Directory { imports: false },
                                "dot",
                                "dot",
                            );
                            ui.close();
                        }
                    });
                    ui.menu_button("Diagrams to PNG (.png)", |ui| {
                        if ui.button("Call graph").clicked() {
                            self.export_diagram(Diagram::CallGraph, "png", "png");
                            ui.close();
                        }
                        if ui.button("Modules").clicked() {
                            self.export_diagram(Diagram::Modules, "png", "png");
                            ui.close();
                        }
                    });
                    ui.menu_button("Diagrams to SVG (.svg)", |ui| {
                        if ui.button("Call graph").clicked() {
                            self.export_diagram(Diagram::CallGraph, "svg", "svg");
                            ui.close();
                        }
                        if ui.button("Types").clicked() {
                            self.export_diagram(Diagram::Types, "svg", "svg");
                            ui.close();
                        }
                        if ui.button("Modules").clicked() {
                            self.export_diagram(Diagram::Modules, "svg", "svg");
                            ui.close();
                        }
                        if ui.button("Directory tree").clicked() {
                            self.export_diagram(
                                Diagram::Directory { imports: false },
                                "svg",
                                "svg",
                            );
                            ui.close();
                        }
                    });
                },
            );
            export
                .response
                .on_hover_text("Export — PNG, Markdown reports, diagrams");

            // F13: the palette is switchable at runtime; the choice applies
            // immediately and the dark values stay the source of truth.
            let view = ui.menu_button(
                crate::icons::glyph(crate::icons::GEAR, 15.0).color(theme::text_secondary()),
                |ui| {
                    let dark = self.theme_mode == theme::ThemeMode::Dark;
                    if ui.selectable_label(dark, "Dark theme").clicked() {
                        self.theme_mode = theme::ThemeMode::Dark;
                        theme::apply_theme(ui.ctx(), self.theme_mode);
                        ui.close();
                    }
                    if ui.selectable_label(!dark, "Light theme").clicked() {
                        self.theme_mode = theme::ThemeMode::Light;
                        theme::apply_theme(ui.ctx(), self.theme_mode);
                        ui.close();
                    }
                    ui.separator();
                    // U1 display polish: density is a theme token, so switching
                    // it re-applies the whole style immediately.
                    let compact = theme::active_density() == theme::Density::Compact;
                    if ui
                        .selectable_label(!compact, "Comfortable spacing")
                        .clicked()
                    {
                        theme::set_density(theme::Density::Comfortable);
                        theme::apply_theme(ui.ctx(), self.theme_mode);
                        ui.close();
                    }
                    if ui.selectable_label(compact, "Compact spacing").clicked() {
                        theme::set_density(theme::Density::Compact);
                        theme::apply_theme(ui.ctx(), self.theme_mode);
                        ui.close();
                    }
                },
            );
            view.response.on_hover_text("View (theme, density, Ctrl+T)");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(repowalk_core::VERSION);
                if let (Some(idx), Some(m)) = (&self.index, &self.cached_metrics) {
                    // Cached once per index (poll_progress): this strip used
                    // to recompute SCC + p99 sorts every single frame.
                    ui.weak(format!(
                        "{} files · {} LOC · {} cycles",
                        idx.files.len(),
                        m.total_loc,
                        m.cycles.len()
                    ));
                }
            });
        });
    }

    /// Bottom status bar: transient status / errors, always-visible feedback.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::space_3();
            if let Some(err) = &self.error {
                ui.colored_label(theme::danger(), format!("✕ {err}"));
                if ui.small_button("dismiss").clicked() {
                    self.error = None;
                }
            } else if !self.status.is_empty() {
                // Dynamic: a long status truncates in its leftover width
                // instead of pushing the "?"-shortcuts affordance off the
                // edge; the full text stays on hover.
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&self.status).color(theme::text_secondary()),
                    )
                    .truncate(),
                )
                .on_hover_text(&self.status);
            } else {
                ui.colored_label(theme::text_muted(), "ready");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .colored_label(theme::text_muted(), "? shortcuts")
                    .on_hover_text("Toggle the keyboard-shortcut overlay")
                    .clicked()
                {
                    self.show_shortcuts = !self.show_shortcuts;
                }
            });
        });
    }

    /// "Discard unsaved edits?" modal: closing a dirty tab (the × on the
    /// dot, or Ctrl+W) used to silently drop the edits with no warning.
    fn discard_edits_confirm(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.pending_close else {
            return;
        };
        let file = self
            .tabs
            .get(idx)
            .and_then(|t| t.file.clone())
            .unwrap_or_default();
        let mut open = true;
        egui::Window::new("Discard unsaved edits?")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(format!(
                    "{file} has unsaved edits (Ctrl+S saves them)."
                )));
                ui.add_space(theme::space_2());
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("Discard").strong()).clicked() {
                        self.pending_close = None;
                        self.close_tab(idx);
                    }
                    if ui.button("Keep editing").clicked() {
                        self.pending_close = None;
                    }
                });
            });
        if !open {
            // × / Esc on the window = keep the edits.
            self.pending_close = None;
        }
    }

    /// Modal-ish open-repo popup (progressive disclosure: path + Learn button).
    fn open_popup(&mut self, ctx: &egui::Context) {
        if !self.show_open_popup {
            return;
        }
        let mut open = true;
        let mut chosen: Option<PathBuf> = None;
        egui::Window::new("Open repository")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Path to a codebase:").color(theme::text_secondary()));
                ui.add_space(theme::space_2());
                let resp = ui.text_edit_singleline(&mut self.repo_input);
                // The advertised keyboard flow (type a path, hit ↵) needs the
                // field focused: without this, ↵ dead-ended (lost_focus never
                // became true because focus was never given).
                resp.request_focus();
                let go = (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.button("Open repository").clicked();
                ui.horizontal(|ui| {
                    // The other way in — no pasting local paths by hand:
                    // the native OS folder dialog.
                    if ui
                        .button("Browse…")
                        .on_hover_text("pick a folder with the OS dialog")
                        .clicked()
                    {
                        self.browse_folder();
                        self.show_open_popup = false;
                    }
                    ui.weak("or paste a local path and hit ↵");
                });
                if go {
                    let path = PathBuf::from(self.repo_input.trim());
                    if !path.as_os_str().is_empty() {
                        chosen = Some(path);
                    }
                }
                // U1: recent repositories, one click back into a codebase.
                if !self.recent_repos.is_empty() {
                    ui.add_space(theme::space_3());
                    ui.separator();
                    ui.label(
                        egui::RichText::new("Recent repositories")
                            .color(theme::text_secondary())
                            .size(theme::FONT_SMALL),
                    );
                    ui.add_space(theme::space_1());
                    for r in &self.recent_repos {
                        let name = std::path::Path::new(r)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| r.clone());
                        if ui.selectable_label(false, name).on_hover_text(r).clicked() {
                            chosen = Some(PathBuf::from(r));
                        }
                    }
                }
            });
        self.show_open_popup = open;
        if let Some(path) = chosen {
            self.repo_input = path.to_string_lossy().to_string();
            self.start_indexing(path);
            self.show_open_popup = false;
        }
    }

    /// Ctrl+K command palette (Hick's-law overflow valve; recognition over recall).
    fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.show_command_palette {
            return;
        }
        // The visible rows, filtered exactly like the Enter path used to —
        // so ↑↓/↵ agree with what is drawn (the audit caught Enter forever
        // running "the first action" regardless).
        let q = self.palette_query.to_lowercase();
        let actions: Vec<crate::app::PaletteAction> = palette_actions(self)
            .into_iter()
            .filter(|a| {
                q.is_empty()
                    || a.label.to_lowercase().contains(&q)
                    || a.hint.to_lowercase().contains(&q)
            })
            .collect();
        // Clamp the keyboard cursor into the visible rows.
        self.palette_cursor = if actions.is_empty() {
            0
        } else {
            self.palette_cursor.min(actions.len() - 1)
        };
        let mut run: Option<crate::app::PaletteAction> = None;
        let width = (ctx.viewport_rect().width() * 0.9).min(380.0);
        // A modal, not a floating Window: the backdrop blocks clicks from
        // reaching the tree/canvas behind it, so dismissing the palette never
        // also selects whatever was underneath the pointer.
        let modal = egui::Modal::new(egui::Id::new("command-palette"))
            .backdrop_color(egui::Color32::from_black_alpha(48))
            .show(ctx, |ui| {
                ui.set_width(width);
                let edit = egui::TextEdit::singleline(&mut self.palette_query)
                    .hint_text("type a command…");
                let resp = ui.add(edit);
                // Ctrl+K used to open a palette you had to CLICK into before
                // you could type — keyboard-only use was impossible.
                resp.request_focus();
                // ↑↓ move the keyboard cursor (consumed so they don't
                // scroll anything else behind the window).
                let (up, down) = ui.input_mut(|i| {
                    (
                        i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                        i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                    )
                });
                let len = actions.len().max(1);
                self.palette_cursor = self
                    .palette_cursor
                    .saturating_add(down)
                    .saturating_sub(up)
                    .min(len - 1);
                ui.add_space(theme::space_2());
                for (idx, action) in actions.iter().enumerate() {
                    let selected = idx == self.palette_cursor;
                    let text = if action.hint.is_empty() {
                        action.label.to_string()
                    } else {
                        format!("{}    ({})", action.label, action.hint)
                    };
                    let label = ui.selectable_label(selected, text);
                    if selected {
                        label.scroll_to_me(Some(egui::Align::Center));
                    }
                    if label.clicked() {
                        run = Some(action.clone());
                    }
                }
                if actions.is_empty() {
                    ui.weak("no matching commands");
                }
                ui.add_space(theme::space_1());
                ui.colored_label(theme::text_muted(), "↑↓ navigate · ↵ run · esc close");
                // ↵ runs the CURSOR row — but only when the user actually
                // typed a query: with an empty palette, Enter used to
                // silently run whatever sat first on the list.
                if ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !self.palette_query.trim().is_empty()
                {
                    run = actions.get(self.palette_cursor).cloned();
                }
            });
        if modal.backdrop_response.clicked() {
            self.show_command_palette = false;
            self.palette_query.clear();
            self.palette_cursor = 0;
        }
        if let Some(action) = run {
            self.show_command_palette = false;
            self.palette_query.clear();
            self.palette_cursor = 0;
            match action.kind {
                PaletteKind::ModeText => self.set_mode(Mode::Text),
                PaletteKind::ModeGraph => self.set_mode(Mode::Graph),
                PaletteKind::ModeFlow => self.set_mode(Mode::Flow),
                PaletteKind::ModeDiagrams => self.set_mode(Mode::Diagrams),
                PaletteKind::ModeRead => self.set_mode(Mode::Read),
                PaletteKind::PanelExplorer => {
                    self.sidebar_tab = sidebar::Tab::Explorer;
                    self.show_sidebar = true;
                }
                PaletteKind::PanelSearch => {
                    self.sidebar_tab = sidebar::Tab::Search;
                    self.show_sidebar = true;
                    self.search_focus = true;
                }
                PaletteKind::QuickOpen => {
                    self.show_quick_open = true;
                    self.quick_open_query.clear();
                }
                PaletteKind::PanelUsage => {
                    self.sidebar_tab = sidebar::Tab::Usage;
                    self.show_sidebar = true;
                }
                PaletteKind::PanelHealth => {
                    self.sidebar_tab = sidebar::Tab::Health;
                    self.show_sidebar = true;
                }
                PaletteKind::PanelNotes => {
                    self.sidebar_tab = sidebar::Tab::Notes;
                    self.show_sidebar = true;
                }
                PaletteKind::PanelOnboard => {
                    self.sidebar_tab = sidebar::Tab::Onboard;
                    self.show_sidebar = true;
                }
                PaletteKind::FocusSearch => {
                    // Same as its sibling PanelSearch: raise the panel THEN
                    // focus — this used to only set the flag, a no-op while
                    // the Search panel wasn't visible.
                    self.sidebar_tab = sidebar::Tab::Search;
                    self.show_sidebar = true;
                    self.search_focus = true;
                }
                PaletteKind::OpenRepo => self.show_open_popup = true,
                PaletteKind::ExportPng => self.export_png(ctx),
                PaletteKind::ExportMd => self.export_markdown(),
                PaletteKind::ExportArchitecture => self.export_architecture_report(),
                PaletteKind::ExportMermaid => {
                    self.export_diagram(Diagram::CallGraph, "mermaid", "mmd")
                }
                PaletteKind::ExportDot => self.export_diagram(Diagram::CallGraph, "dot", "dot"),
                PaletteKind::ExportSvg => self.export_diagram(Diagram::CallGraph, "svg", "svg"),
                PaletteKind::ToggleTheme => {
                    self.theme_mode = match self.theme_mode {
                        theme::ThemeMode::Dark => theme::ThemeMode::Light,
                        theme::ThemeMode::Light => theme::ThemeMode::Dark,
                    };
                    theme::apply_theme(ctx, self.theme_mode);
                }
                PaletteKind::Shortcuts => self.show_shortcuts = !self.show_shortcuts,
                PaletteKind::ClearSelection => self.clear_transient(),
                PaletteKind::FocusGraph(sel) => self.focus_in_graph(sel),
                PaletteKind::CallSites(id) => self.show_call_sites(&id),
            }
        }
    }

    /// Keyboard-shortcut overlay (`?`) — laid out as a two-column grid.
    fn shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts {
            return;
        }
        let mut open = true;
        egui::Window::new("Keyboard shortcuts")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("shortcut-grid")
                    .num_columns(2)
                    .spacing([theme::space_6(), theme::space_1()])
                    .show(ui, |ui| {
                        for (keys, desc) in [
                            ("Tab", "Cycle Text / Graph / Flow / Diagrams / Read"),
                            ("Ctrl+E", "Reading view for the open file"),
                            ("Ctrl+K", "Command palette"),
                            ("Ctrl+P", "Quick open a file"),
                            ("/", "Raise the Search panel and focus it"),
                            ("j / k", "Move through sidebar lists"),
                            ("Enter", "Jump to / select"),
                            ("g", "Focus graph"),
                            ("Ctrl+W", "Close the active tab (ask first if unsaved)"),
                            ("Ctrl+Tab", "Next tab"),
                            ("Ctrl+B", "Show / hide the sidebar"),
                            ("Esc", "Clear selection / trace / dialogs"),
                            ("Ctrl+S", "Save the edited file"),
                            ("Ctrl+T", "Toggle light / dark theme"),
                            ("?", "Show this overlay"),
                        ] {
                            ui.monospace(egui::RichText::new(keys).color(theme::accent()));
                            ui.label(egui::RichText::new(desc).color(theme::text_secondary()));
                            ui.end_row();
                        }
                    });
            });
        self.show_shortcuts = open;
    }

    /// Centered progress overlay while indexing (feedback principle).
    fn progress_overlay(&mut self, ui: &egui::Ui) {
        // No repository has been opened yet: there is no indexing run to report,
        // so don't float a ghost "learning…" spinner over the open-repo card.
        if self.repo.is_none() || self.index.is_some() || self.error.is_some() {
            return;
        }
        let (done, total, phase, variables, cfgs) = {
            let p = self.progress.lock().unwrap();
            (p.done, p.total, p.phase.clone(), p.variables, p.cfgs)
        };
        egui::Area::new(egui::Id::new("progress-overlay"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(220.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(if phase.is_empty() {
                            "learning…".to_string()
                        } else if total > 0 {
                            format!("{phase} · {done}/{total} files…")
                        } else {
                            format!("{phase}…")
                        });
                    });
                    // Live extraction counts (DSN-4 flagged these as missing).
                    if variables > 0 || cfgs > 0 {
                        ui.add_space(theme::space_1());
                        ui.label(
                            egui::RichText::new(format!(
                                "{variables} variables · {cfgs} control-flow graphs so far"
                            ))
                            .size(theme::FONT_SMALL)
                            .color(theme::text_secondary()),
                        );
                    }
                });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Window title carries the repository name (and only changes when the
        // open repo changes), so the OS task switcher can tell windows apart.
        let want_title = match &self.repo {
            Some(p) => {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| p.to_string_lossy().to_string());
                format!("{name} — repowalk")
            }
            None => "repowalk".to_string(),
        };
        let current_title = ctx.input(|i| i.viewport().title.clone());
        if current_title.as_deref() != Some(want_title.as_str()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(want_title));
        }

        self.poll_progress();
        // U1: keep the persisted graph layout in sync with the live view.
        self.graph_layout = crate::graph::render::load_state(&ctx).layout;
        self.adopt_folder_pick();
        self.handle_keyboard(&ctx);
        self.consume_screenshot_event(&ctx);
        self.maybe_autoshot(&ctx);

        // Top toolbar strip (the VS Code title/menu row).
        egui::Frame::new()
            .fill(theme::surface_e0())
            .inner_margin(egui::Margin::symmetric(
                theme::space_3() as i8,
                theme::space_2() as i8,
            ))
            .show(ui, |ui| {
                ui.set_min_height(theme::TOOLBAR_HEIGHT - theme::space_4());
                self.toolbar(ui);
            });
        ui.separator();

        // The activity bar: the icon strip that selects the side panel.
        egui::Panel::left("activity_bar")
            .resizable(false)
            .exact_size(theme::ACTIVITY_BAR_WIDTH)
            .frame(
                egui::Frame::new()
                    .fill(theme::surface_e1())
                    .inner_margin(egui::Margin::symmetric(0, theme::space_2() as i8)),
            )
            .show(ui, |ui| {
                activity_bar(self, ui);
            });

        // The side panel itself (Ctrl+B hides it). Its cap is dynamic: the
        // panel may never claim more than ~55% of the screen, so on a small
        // window the central pane keeps a working majority.
        if self.show_sidebar {
            let screen_w = ctx.viewport_rect().width();
            let max_side = (screen_w * 0.55).clamp(theme::SIDEBAR_MIN + 40.0, theme::SIDEBAR_MAX);
            egui::Panel::left("sidebar")
                .resizable(true)
                .default_size(theme::SIDEBAR_DEFAULT)
                .min_size(theme::SIDEBAR_MIN)
                .max_size(max_side)
                .show(ui, |ui| {
                    ui.add_space(theme::space_1());
                    sidebar::ui(ui, self);
                });
        }

        // Central pane: tab strip → breadcrumbs → the active document view.
        let mode = self.mode;
        egui::CentralPanel::default().show(ui, |ui| {
            // While reading diagrams, the active tab keeps the sub-tab truthful.
            if mode == Mode::Diagrams {
                let diagrams_tab = self.diagrams.tab;
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    tab.diagrams = diagrams_tab;
                }
            }
            tabs::tab_strip(ui, self);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), theme::BREADCRUMB_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add_space(theme::space_3());
                    tabs::breadcrumbs(ui, self);
                },
            );
            theme::separator(ui);
            ui.add_space(theme::space_1());
            match mode {
                Mode::Text => text::ui(ui, self),
                Mode::Graph => graph::ui(ui, self),
                Mode::Flow => flow::ui(&ctx, ui, self),
                Mode::Diagrams => diagrams::ui(ui, self),
                Mode::Read => read::ui(ui, self),
            }
        });

        // Bottom status bar.
        ui.separator();
        egui::Frame::new()
            .fill(theme::surface_e0())
            .inner_margin(egui::Margin::symmetric(
                theme::space_3() as i8,
                theme::space_1() as i8,
            ))
            .show(ui, |ui| {
                ui.set_min_height(theme::STATUS_BAR_HEIGHT - theme::space_2());
                self.status_bar(ui);
            });

        // Overlays.
        self.open_popup(&ctx);
        self.command_palette(&ctx);
        self.shortcuts_window(&ctx);
        self.discard_edits_confirm(&ctx);
        quick_open::ui(ui, self);
        self.progress_overlay(ui);
    }

    /// U1: persist the durable session on exit. eframe calls this on shutdown
    /// (and periodically) when the `persistence` feature is on.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let session = Session {
            repo: self.repo.as_ref().map(|p| p.to_string_lossy().to_string()),
            recent_repos: self.recent_repos.clone(),
            theme: self.theme_mode,
            show_sidebar: self.show_sidebar,
            tabs: self.tabs.clone(),
            active_tab: self.active_tab,
            mode: self.mode,
            sidebar_tab: self.sidebar_tab,
            graph_layout: self.graph_layout,
            density: theme::active_density(),
        };
        eframe::set_value(storage, SESSION_KEY, &session);
    }
}

// ── Toolbar helpers ─────────────────────────────────────────────────────────

/// The activity bar (B5-04): one monogram button per side panel, stacked
/// vertically; the active one gets the accent border on its left edge, the way
/// VS Code highlights the icon column.
fn activity_bar(app: &mut App, ui: &mut egui::Ui) {
    let items = [
        (sidebar::Tab::Explorer, icons::FILES, "Explorer"),
        (sidebar::Tab::Search, icons::SEARCH, "Search"),
        (sidebar::Tab::Map, icons::MAP, "Map"),
        (sidebar::Tab::Usage, icons::USAGE, "Usage"),
        (sidebar::Tab::Health, icons::HEALTH, "Health"),
        (sidebar::Tab::Notes, icons::NOTES, "Notes"),
        (sidebar::Tab::Onboard, icons::OWNER_GUIDE, "Repo 101"),
    ];
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::space_2();
        for (tab, icon, name) in items {
            let active = app.sidebar_tab == tab;
            let size = egui::vec2(
                theme::ACTIVITY_BAR_WIDTH - 2.0 * theme::space_2(),
                theme::space_6(),
            );
            let (_, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            let resp = resp.on_hover_text(format!(
                "{name} panel{}",
                if active {
                    " — click again to close"
                } else {
                    ""
                }
            ));
            if active {
                let edge = egui::Rect::from_min_max(
                    resp.rect.min,
                    egui::pos2(resp.rect.min.x + 2.0, resp.rect.max.y),
                );
                ui.painter()
                    .rect_filled(edge, egui::CornerRadius::ZERO, theme::accent());
            }
            ui.painter().text(
                resp.rect.center(),
                egui::Align2::CENTER_CENTER,
                icon.to_string(),
                egui::FontId::new(
                    theme::ACTIVITY_ICON,
                    egui::FontFamily::Name(icons::FONT_NAME.into()),
                ),
                if active {
                    theme::text_primary()
                } else {
                    theme::text_secondary()
                },
            );
            if resp.clicked() {
                // Toggle semantics (user request): the icon of the panel that
                // is already open closes it; clicking any other icon opens
                // that panel. Ctrl+B stays the global show/hide shortcut.
                if active && app.show_sidebar {
                    app.show_sidebar = false;
                } else {
                    app.sidebar_tab = tab;
                    app.show_sidebar = true;
                }
            }
        }
    });
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
        if ui
            .button(icons::glyph(icons::GEAR, 16.0).color(theme::text_muted()))
            .on_hover_text("Keyboard shortcuts")
            .clicked()
        {
            app.show_shortcuts = !app.show_shortcuts;
        }
    });
}

/// Segmented-control segment for Text/Graph mode (active = accent top-border).
fn mode_segment(ui: &mut egui::Ui, label: &str, shortcut: &str, active: bool) -> egui::Response {
    let text = if active {
        egui::RichText::new(label)
            .color(theme::text_primary())
            .strong()
    } else {
        egui::RichText::new(label).color(theme::text_secondary())
    };
    let resp = ui.add(egui::Button::new(text).frame(false));
    let resp = resp.on_hover_text(format!("{label} mode ({shortcut})"));
    if active {
        let rect = resp.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - 2.0), rect.max),
            egui::CornerRadius::ZERO,
            theme::accent(),
        );
    }
    resp
}

// ── Command palette model ───────────────────────────────────────────────────

#[derive(Clone)]
enum PaletteKind {
    ModeText,
    ModeGraph,
    ModeFlow,
    ModeDiagrams,
    ModeRead,
    PanelExplorer,
    PanelSearch,
    QuickOpen,
    PanelUsage,
    PanelHealth,
    PanelNotes,
    PanelOnboard,
    FocusSearch,
    OpenRepo,
    ExportPng,
    ExportMd,
    ExportArchitecture,
    ExportMermaid,
    ExportDot,
    ExportSvg,
    ToggleTheme,
    Shortcuts,
    ClearSelection,
    /// U3: centre the graph on the current selection.
    FocusGraph(Selection),
    /// U3: open the References panel for a symbol (call-site search).
    CallSites(String),
}

#[derive(Clone)]
struct PaletteAction {
    label: String,
    hint: &'static str,
    kind: PaletteKind,
}

fn palette_actions(app: &App) -> Vec<PaletteAction> {
    let mut actions = vec![
        PaletteAction {
            label: "Switch to Text mode".to_string(),
            hint: "Tab",
            kind: PaletteKind::ModeText,
        },
        PaletteAction {
            label: "Switch to Graph mode".to_string(),
            hint: "Tab / g",
            kind: PaletteKind::ModeGraph,
        },
        PaletteAction {
            label: "Switch to Flow mode".to_string(),
            hint: "Tab",
            kind: PaletteKind::ModeFlow,
        },
        PaletteAction {
            label: "Switch to Diagrams mode".to_string(),
            hint: "Tab",
            kind: PaletteKind::ModeDiagrams,
        },
        PaletteAction {
            label: "Show variables panel".to_string(),
            hint: "",
            kind: PaletteKind::PanelUsage,
        },
        PaletteAction {
            label: "Show Explorer".to_string(),
            hint: "Ctrl+B to toggle the sidebar",
            kind: PaletteKind::PanelExplorer,
        },
        PaletteAction {
            label: "Show search panel".to_string(),
            hint: "/",
            kind: PaletteKind::PanelSearch,
        },
        PaletteAction {
            label: "Show repository health panel".to_string(),
            hint: "",
            kind: PaletteKind::PanelHealth,
        },
        PaletteAction {
            label: "Show notes panel".to_string(),
            hint: "",
            kind: PaletteKind::PanelNotes,
        },
        PaletteAction {
            label: "Show Repo 101 (onboarding)".to_string(),
            hint: "",
            kind: PaletteKind::PanelOnboard,
        },
        PaletteAction {
            label: "Focus search".to_string(),
            hint: "/",
            kind: PaletteKind::FocusSearch,
        },
        PaletteAction {
            label: "Open repository…".to_string(),
            hint: "",
            kind: PaletteKind::OpenRepo,
        },
        PaletteAction {
            label: "Quick open a file".to_string(),
            hint: "Ctrl+P",
            kind: PaletteKind::QuickOpen,
        },
        PaletteAction {
            label: "Export window to PNG".to_string(),
            hint: "",
            kind: PaletteKind::ExportPng,
        },
        PaletteAction {
            label: "Export tour+health to Markdown".to_string(),
            hint: "",
            kind: PaletteKind::ExportMd,
        },
        PaletteAction {
            label: "Export architecture report to Markdown".to_string(),
            hint: "",
            kind: PaletteKind::ExportArchitecture,
        },
        PaletteAction {
            label: "Export call graph to Mermaid".to_string(),
            hint: "",
            kind: PaletteKind::ExportMermaid,
        },
        PaletteAction {
            label: "Export call graph to Graphviz DOT".to_string(),
            hint: "",
            kind: PaletteKind::ExportDot,
        },
        PaletteAction {
            label: "Export call graph to SVG".to_string(),
            hint: "",
            kind: PaletteKind::ExportSvg,
        },
        PaletteAction {
            label: "Toggle light / dark theme".to_string(),
            hint: "Ctrl+T",
            kind: PaletteKind::ToggleTheme,
        },
        PaletteAction {
            label: "Toggle keyboard shortcuts".to_string(),
            hint: "?",
            kind: PaletteKind::Shortcuts,
        },
        PaletteAction {
            label: "Clear selection / trace".to_string(),
            hint: "Esc",
            kind: PaletteKind::ClearSelection,
        },
    ];

    // U2: the reading view entry names the open document when there is one.
    let label = match app.open_file.as_deref() {
        Some(file) => format!("Reading view for {file}"),
        None => "Switch to Reading view".to_string(),
    };
    actions.insert(
        4,
        PaletteAction {
            label,
            hint: "Ctrl+E",
            kind: PaletteKind::ModeRead,
        },
    );

    // U3: selection verbs — centre the graph on the current hit, and open its
    // call sites in the References panel (resolved vs name-only split).
    if let Some(sel) = app.selection.clone() {
        let name = match &sel {
            Selection::Symbol(id) => app
                .index
                .as_ref()
                .and_then(|idx| idx.symbols.iter().find(|s| s.id == *id))
                .map(|s| s.name.clone())
                .unwrap_or_else(|| id.clone()),
            Selection::File(path) => path.clone(),
        };
        actions.push(PaletteAction {
            label: format!("Focus {name} in the graph"),
            hint: "Graph",
            kind: PaletteKind::FocusGraph(sel.clone()),
        });
        if let Selection::Symbol(id) = sel {
            actions.push(PaletteAction {
                label: format!("Find call sites of {name}"),
                hint: "Usage",
                kind: PaletteKind::CallSites(id),
            });
        }
    }
    actions
}

#[cfg(test)]
#[path = "shell_probe.rs"]
mod shell_probe;
