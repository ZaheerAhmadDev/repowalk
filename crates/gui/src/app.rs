//! AppState, layout shell, mode toggle, keyboard, selection sync (plan §4.2-4.3).
//! Redesigned around the `theme` token system: toolbar (segmented control +
//! export menu), sidebar, central pane, status bar. OWNER: RSK-14.
use eframe::egui;
use repowalk_core::analysis::Analysis;
use repowalk_core::export::Diagram;
use repowalk_core::model::Index;
use std::path::PathBuf;
use std::sync::Arc;

#[path = "repository_open.rs"]
mod repository_open;
use repository_open::{LearnedRepository, OpenEvent, RepositoryOpen};

use crate::atlas::workspace::{self, Page};
use crate::theme;
use crate::{diagrams, flow, graph, icons, quick_open, read, sidebar, tabs, text, usage};

/// (edges, symbols, edge_calls, edge_imports) signature guarding graph rebuilds.
pub type GraphState = ((usize, usize, bool, bool), crate::graph::render::WalkGraph);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    #[default]
    Text,
    Atlas,
    Graph,
    Flow,
    /// v2: CFG / type / module diagrams (F2, F3).
    Diagrams,
    /// v3 U2: the stitched "explain this file" reading view.
    Read,
}

pub use crate::search_rows::{Selection, SortBy};

/// What the A→B trace picker is waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TracePick {
    #[default]
    None,
    PickA,
    PickB,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowClose {
    Idle,
    Confirming,
    Confirmed,
}

pub struct App {
    pub reader: text::reader::Reader,
    source_request: Option<String>,
    pub workspace: workspace::Workspace,
    pub atlas: crate::atlas::Atlas,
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
    palette_sources: Option<(String, Vec<PaletteAction>)>,
    /// Audit fix: which row the palette keyboard cursor is on (↑↓ + ↵).
    pub palette_cursor: usize,
    /// Audit fix: a tab close that needs a "discard unsaved edits?" answer.
    pub pending_close: Option<String>,
    window_close: WindowClose,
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
    screenshot_tx: std::sync::mpsc::Sender<(PathBuf, Arc<egui::ColorImage>)>,
    screenshot_rx: std::sync::mpsc::Receiver<(PathBuf, Arc<egui::ColorImage>)>,
    repository_open: RepositoryOpen,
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
    pub health: crate::health::Review,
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
    #[serde(default)]
    pub reduce_motion: bool,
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
            reduce_motion: false,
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
        if self.mode == Mode::Diagrams {
            app.diagrams.tab = app.tabs[app.active_tab].diagrams;
        }
        app.sidebar_tab = self.sidebar_tab;
        if let Some(file) = app.tabs[app.active_tab].file.clone() {
            app.open_file_with(file, None);
        }
    }
}

/// eframe storage key for the persisted [`Session`].
const SESSION_KEY: &str = "repowalk_session";

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut args = std::env::args().skip(1);
        let repo = args.next().map(PathBuf::from);
        let source = args
            .next()
            .filter(|arg| arg == "--code")
            .and_then(|_| args.next());
        Self::launch(cc, repo, source)
    }

    fn launch(
        cc: &eframe::CreationContext<'_>,
        cli_repo: Option<PathBuf>,
        source_request: Option<String>,
    ) -> Self {
        // U1: restore the durable session (theme, last repo, tabs, sidebar).
        let session = cc
            .storage
            .and_then(|s| eframe::get_value::<Session>(s, SESSION_KEY))
            .unwrap_or_default();
        theme::set_density(session.density);
        theme::set_reduced_motion(session.reduce_motion);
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

        let (screenshot_tx, screenshot_rx) = std::sync::mpsc::channel();
        let mut app = App {
            reader: Default::default(),
            source_request,
            workspace: workspace::Workspace::restore(cc),
            atlas: Default::default(),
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
            palette_sources: None,
            palette_cursor: 0,
            pending_close: None,
            window_close: WindowClose::Idle,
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
            screenshot_tx,
            screenshot_rx,
            repository_open: RepositoryOpen::new(cc.egui_ctx.clone()),
            status: String::new(),
            tabs: vec![crate::tabs::TabView::default()],
            active_tab: 0,
            show_quick_open: false,
            quick_open_query: String::new(),
            quick_open_regex: false,
            show_sidebar: session.show_sidebar,
            graph_state: None,
            health: Default::default(),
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
        self.repository_open.start(repo);
        self.error = None;
        self.status = "learning…".to_string();
    }

    pub fn browse_folder(&mut self) {
        self.repository_open.browse(false);
    }

    pub fn browse_git_tree(&mut self) {
        self.repository_open.browse(true);
    }
    fn adopt_folder_pick(&mut self) {
        if let Some(path) = self.repository_open.poll_folder_pick() {
            let path = if self.repository_open.git_tree {
                let Some(root) = repository_open::git_root(&path) else {
                    self.repo_input = path.to_string_lossy().into_owned();
                    self.error=Some("No Git working tree found. Open the selected folder directly or choose a different checkout.".into());
                    self.show_open_popup = true;
                    return;
                };
                root
            } else {
                path
            };
            self.repo_input = path.to_string_lossy().into_owned();
            self.start_indexing(path);
        }
    }

    pub(crate) fn indexing_progress(&self) -> Option<repowalk_core::learn::LearnProgress> {
        self.repository_open.progress()
    }

    /// Keep the active workspace intact until the destination is ready to adopt.
    pub fn poll_progress(&mut self) {
        match self.repository_open.poll(!self.dirty_edits.is_empty()) {
            Some(OpenEvent::Adopt(repo, learned)) => self.finish_open(repo, *learned),
            Some(OpenEvent::ConfirmDiscard) => self.status.clear(),
            Some(OpenEvent::Failed(error)) => {
                self.error = Some(error);
                self.status.clear();
            }
            None => {}
        }
    }

    fn finish_open(&mut self, repo: PathBuf, learned: LearnedRepository) {
        let resume = self.restore.is_some() || self.source_request.is_some();
        self.adopt_repository(repo, learned);
        if !resume {
            self.workspace.page = Page::Overview;
        }
    }

    fn adopt_repository(&mut self, repo: PathBuf, learned: LearnedRepository) {
        self.workspace.remember(&self.atlas);
        self.workspace.switch(&repo);
        let idx = Arc::new(learned.index);
        self.remember_recent(&repo);
        self.repo = Some(repo);
        self.error = None;
        self.selection = None;
        self.trace = None;
        self.trace_pick = TracePick::None;
        self.pending_trace_a = None;
        self.jump_line = None;
        self.list_cursor = 0;
        self.search_focus = false;
        self.pending_close = None;
        self.reader = Default::default();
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
        self.health = Default::default();
        let files = idx.files.len();
        self.cached_metrics = Some(Arc::new(learned.metrics));
        self.atlas = crate::atlas::Atlas::new(learned.catalog);
        self.set_mode(Mode::Atlas);
        self.palette_sources = None;
        self.index = Some(idx);
        self.sidebar_tab = sidebar::Tab::Onboard;
        let analysis = learned.analysis;
        self.status = learned.warning.unwrap_or_else(|| {
            format!(
                "Indexed {files} files   ·   {} variables   ·   {} control flows   ·   {} types",
                analysis.variables.len(),
                analysis.cfgs.len(),
                analysis.types.len(),
            )
        });
        self.analysis = Some(Arc::new(analysis));
        if let Some(session) = self.restore.take() {
            let same_repo = self
                .repo
                .as_ref()
                .map(|p| Some(p.to_string_lossy().to_string()) == session.repo)
                .unwrap_or(false);
            if same_repo {
                session.restore_tabs_into(self);
                self.show_sidebar = session.show_sidebar;
                self.workspace.resume(&mut self.atlas);
                if self.source_request.is_none()
                    && self.workspace.page == Page::Explore
                    && self.mode == Mode::Text
                {
                    if let Some(mark) = self
                        .workspace
                        .last_read()
                        .filter(|mark| self.open_file.as_ref() == Some(&mark.file))
                        .cloned()
                    {
                        mark.open(self);
                    }
                }
            }
        }
        if let Some(request) = self.source_request.take() {
            let (path, line) = request
                .rsplit_once(':')
                .and_then(|(p, l)| l.parse::<usize>().ok().map(|n| (p, n)))
                .unwrap_or((&request, 1));
            if self
                .index
                .as_ref()
                .is_some_and(|idx| idx.files.iter().any(|f| f.path == path))
            {
                self.select(Selection::File(path.into()));
                self.set_mode(Mode::Text);
                self.show_sidebar = false;
                self.jump_line = Some(line);
            } else {
                self.error = Some(format!("Source path is outside this index · {path}"));
            }
        }
    }

    /// One selection drives every pane (plan §4.2). File selections also open
    /// or activate a document tab (the VS Code-shell behaviour).
    pub fn select(&mut self, sel: Selection) {
        self.workspace.page = Page::Explore;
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
        self.show_call_sites_mode(id, usage::CallSitesMode::All);
    }

    /// The search row's stricter verb: only call sites the index resolved.
    pub fn show_resolved_call_sites(&mut self, id: &str) {
        self.show_call_sites_mode(id, usage::CallSitesMode::Resolved);
    }

    fn show_call_sites_mode(&mut self, id: &str, mode: usage::CallSitesMode) {
        self.select(Selection::Symbol(id.to_string()));
        self.usage.tab = usage::UsageTab::Refs;
        self.usage.show_calls = Some(mode);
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
            self.pending_close = self.tabs[idx].file.clone();
        } else {
            self.close_tab(idx);
        }
    }

    /// Change the reading mode of the active document. Every mode switch (the
    /// toolbar segments, the Tab/g keys, the palette) goes through here so the
    /// tab strip and the mode stay one truth.
    pub fn set_mode(&mut self, mode: Mode) {
        self.workspace.page = Page::Explore;
        self.atlas.expanded = false;
        if mode == Mode::Atlas {
            self.sidebar_tab = sidebar::Tab::Onboard;
            self.show_sidebar = true;
            self.atlas.follow(self.selection.as_ref());
        }
        let mut jump = if mode == Mode::Text {
            self.jump_line
        } else {
            None
        };
        if self.mode == Mode::Atlas && matches!(mode, Mode::Text | Mode::Read) {
            if let Some(sel) = self.selection.clone() {
                self.select(sel);
                jump = self.jump_line;
                if self.sidebar_tab == sidebar::Tab::Onboard {
                    self.show_sidebar = false;
                }
            }
        }
        self.mode = mode;
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.mode = mode;
            if mode == Mode::Diagrams {
                tab.diagrams = self.diagrams.tab;
            }
        }
        self.jump_line = jump;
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
        if self.repository_open.pending_discard_path().is_some() {
            return;
        }
        use egui::Key;
        let mods = ctx.input(|i| i.modifiers);
        let pressed = |key| ctx.input(|i| i.key_pressed(key));
        let plain = |key| mods.is_none() && pressed(key);
        let ctrl = |key| mods.ctrl && !mods.shift && pressed(key);
        let esc = pressed(Key::Escape);
        let ctrl_k = mods.ctrl && pressed(Key::K);
        let ctrl_p = ctrl(Key::P);
        // When a text field holds focus, the vim-ish bare keys (`g`, Tab,
        // Enter, j/k, /, ?) belong to the character the user is typing —
        // without this gate every `g` in the editor flipped the pane to
        // Graph. Ctrl-combos keep working while editing.
        let editing = ctx.egui_wants_keyboard_input();
        if self.atlas.finder.open {
            if esc {
                self.atlas.finder.open = false;
            }
            return;
        }
        if self.atlas.assistant.visible() {
            if esc {
                self.atlas.assistant.close();
            }
            return;
        }
        if self.show_command_palette {
            // While the palette is open, only Esc / Ctrl+K apply globally.
            if esc || ctrl_k {
                self.show_command_palette = false;
                self.palette_query.clear();
                self.palette_cursor = 0;
            }
            return;
        }
        if ctrl_k {
            self.show_command_palette = true;
            self.show_quick_open = false; // one overlay at a time
            self.palette_query.clear();
            return;
        }
        if mods.ctrl && pressed(Key::T) {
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
        if ctrl(Key::B) {
            self.show_sidebar = !self.show_sidebar;
        }
        if ctrl(Key::W) {
            self.request_close_tab(self.active_tab);
        }
        if mods.ctrl && pressed(Key::Tab) && self.tabs.len() > 1 {
            let next = (self.active_tab + 1) % self.tabs.len();
            self.activate_tab(next);
        }
        if plain(Key::Tab) && !editing {
            self.set_mode(match self.mode {
                Mode::Text => Mode::Graph,
                Mode::Graph => Mode::Flow,
                Mode::Flow => Mode::Diagrams,
                Mode::Diagrams => Mode::Read,
                Mode::Read | Mode::Atlas => Mode::Text,
            });
        }
        if esc && self.atlas.expanded {
            self.atlas.expanded = false;
            return;
        }
        if plain(Key::Slash) && !editing {
            self.open_panel(ctx, sidebar::Tab::Search);
        }
        if esc {
            self.pending_graph_focus = None;
            self.clear_transient();
            self.show_shortcuts = false;
            self.show_open_popup = false;
        }
        if pressed(Key::Questionmark) && !(mods.ctrl || mods.alt || mods.command || editing) {
            self.show_shortcuts = !self.show_shortcuts;
        }
        if plain(Key::G) && !editing {
            self.set_mode(Mode::Graph);
        }
        if ctrl(Key::S) {
            self.save_open_file();
        }
        if ctrl(Key::E) && !editing {
            // U2: open the reading view for the current document. It falls back
            // to the selection when no file buffer is open yet.
            self.set_mode(Mode::Read);
        }
        if !editing {
            self.navigate_sidebar(plain(Key::J), plain(Key::K), pressed(Key::Enter));
        }
    }

    fn navigate_sidebar(&mut self, j: bool, k: bool, enter: bool) {
        if (j || k)
            && self.show_sidebar
            && self.mode == Mode::Atlas
            && self.sidebar_tab == sidebar::Tab::Onboard
            && self.atlas.step_tour(j)
        {
            return;
        }
        let navigate = self.mode == Mode::Text || self.sidebar_tab == sidebar::Tab::Search;
        if j || k || (enter && navigate) {
            let items = self.sidebar_list_entries();
            if j {
                self.list_cursor = self.list_cursor.saturating_add(1);
            }
            if k {
                self.list_cursor = self.list_cursor.saturating_sub(1);
            }
            self.list_cursor = self.list_cursor.min(items.len().saturating_sub(1));
            if enter && navigate {
                if let Some(sel) = items.get(self.list_cursor) {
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
        if self.sidebar_tab == sidebar::Tab::Search {
            return crate::search_rows::rows(
                idx,
                &self.query,
                self.search_regex,
                self.sort,
                self.cached_metrics.as_deref(),
            )
            .0
            .iter()
            .map(crate::search_rows::Row::selection)
            .collect();
        }
        let mut entries: Vec<Selection> = self
            .atlas
            .tour(idx)
            .iter()
            .take(20)
            .map(|t| Selection::File(t.path.clone()))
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
                    "atlas" => Some(Mode::Atlas),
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
        self.request_png_screenshot(ctx, PathBuf::from(path));
    }

    fn request_png_screenshot(&self, ctx: &egui::Context, path: PathBuf) {
        let sender = self.screenshot_tx.clone();
        let repaint = ctx.clone();
        crate::export::png::request_screenshot(ctx, move |image| {
            let _ = sender.send((path, image));
            repaint.request_repaint();
        });
    }

    /// Drain completed screenshot callbacks and write image files (RSK-23).
    fn consume_screenshot_event(&mut self) {
        for (path, image) in self.screenshot_rx.try_iter() {
            match crate::export::png::save_png(&image, &path) {
                Ok(()) => self.status = format!("saved {}", path.display()),
                Err(e) => self.error = Some(format!("png export failed: {e}")),
            }
        }
    }

    /// PNG export entry (RSK-23): request a viewport screenshot.
    pub fn export_png(&mut self, ctx: &egui::Context) {
        let Some(repo) = self.repo.clone() else {
            self.error = Some("open a repository first".to_string());
            return;
        };
        self.request_png_screenshot(ctx, repo.join("repowalk-graph.png"));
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
        let md = repowalk_core::export::checkout_report(&repo, &idx, &analysis);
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
    fn lenses(&mut self, ui: &mut egui::Ui) {
        for (mode, label, hint) in [
            (Mode::Atlas, "Atlas", "Explore dependencies"),
            (Mode::Text, "Code", "Source and summary · Ctrl+E"),
            (Mode::Graph, "Graph", "g"),
            (Mode::Flow, "Flow", "Trace a path"),
            (
                Mode::Diagrams,
                "Diagrams",
                "Control flow, types and modules",
            ),
        ] {
            if mode == Mode::Text && self.index.is_some() {
                continue;
            }
            if mode_segment(
                ui,
                label,
                hint,
                self.mode == mode || (mode == Mode::Text && self.mode == Mode::Read),
            )
            .clicked()
            {
                self.set_mode(mode);
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let width = ui.available_width();
            let compact = width < 1020.;
            ui.spacing_mut().item_spacing.x = if compact { 2. } else { theme::space_1() };
            ui.spacing_mut().button_padding.x = if width < 700. {
                2.
            } else if compact {
                6.
            } else {
                theme::space_3()
            };
            if !compact {
                crate::atlas::brand(ui);
                ui.separator();
            }
            if self.index.is_some() {
                workspace::navigation(ui, self);
            } else {
                self.lenses(ui);
            }
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if (self.repo.is_none() || width < 1150.)
                    && ui
                        .button(icons::glyph(icons::OPEN, 16.))
                        .on_hover_text("Open repository")
                        .clicked()
                {
                    self.show_open_popup = true;
                }
                // F13: the palette is switchable at runtime; the choice applies
                // immediately and the dark values stay the source of truth.
                let view = ui.menu_button(
                    crate::icons::glyph(crate::icons::GEAR, 15.0).color(theme::text_secondary()),
                    |ui| {
                        if self.index.is_some() {
                            self.workspace.depth_control(ui);
                            ui.separator();
                        }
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
                        ui.separator();
                        ui.weak(format!(
                            "Interface scale  {:.0}%",
                            ui.ctx().zoom_factor() * 100.
                        ));
                        egui::gui_zoom::zoom_menu_buttons(ui);
                        ui.separator();
                        let mut reduce = theme::reduced_motion();
                        if ui
                            .checkbox(&mut reduce, "Reduce motion")
                            .on_hover_text("Skip interface transitions and the graph focus pulse")
                            .changed()
                        {
                            theme::set_reduced_motion(reduce);
                            theme::apply_theme(ui.ctx(), self.theme_mode);
                        }
                    },
                );
                view.response
                    .on_hover_text("View (theme, spacing, zoom, motion)");

                self.export_menu(ui);
                if ui
                    .button(if compact { "Keys" } else { "Commands" })
                    .on_hover_text("Command palette (Ctrl+K)")
                    .clicked()
                {
                    self.show_command_palette = true;
                    self.palette_query.clear();
                }
                if ui
                    .button(icons::glyph(icons::SEARCH, 16.))
                    .on_hover_text("Quick open a file (Ctrl+P)")
                    .clicked()
                {
                    self.show_quick_open = true;
                    self.quick_open_query.clear();
                }
            });
        });
    }

    fn export_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(icons::glyph(icons::EXPORT_ICON, 16.), |ui| {
            ui.strong("Export");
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
            for (title, format, ext) in [
                ("Mermaid", "mermaid", "mmd"),
                ("Graphviz DOT", "dot", "dot"),
                ("PNG", "png", "png"),
                ("SVG", "svg", "svg"),
            ] {
                ui.menu_button(format!("Diagrams to {title} (.{ext})"), |ui| {
                    for (name, diagram) in [
                        ("Call graph", Diagram::CallGraph),
                        ("Modules", Diagram::Modules),
                        ("Types", Diagram::Types),
                        ("Directory tree", Diagram::Directory { imports: false }),
                    ] {
                        if format == "png"
                            && !matches!(diagram, Diagram::CallGraph | Diagram::Modules)
                        {
                            continue;
                        }
                        if ui.button(name).clicked() {
                            self.export_diagram(diagram, format, ext);
                            ui.close();
                        }
                    }
                });
            }
        })
        .response
        .on_hover_text("Export diagrams and reports");
    }

    /// Bottom status bar: transient status / errors, always-visible feedback.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::space_3();
            if let Some(err) = &self.error {
                ui.colored_label(theme::danger(), format!("Error: {err}"));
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
        // Tabs may move while confirmation is open. Never discard by
        // position, or retain an abandoned buffer for the next open.
        let Some(file) = self.pending_close.clone() else {
            return;
        };
        let Some(idx) = self
            .tabs
            .iter()
            .position(|t| t.file.as_ref() == Some(&file))
            .filter(|_| self.dirty_edits.contains(&file))
        else {
            self.pending_close = None;
            return;
        };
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
                        self.editor_buffers.remove(&file);
                        self.dirty_edits.remove(&file);
                        self.workspace.preview_reset();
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
                ui.set_width(400.);
                ui.horizontal(|ui|{
                    if ui.button("Open Git worktree").on_hover_text("Pick any folder inside a local Git checkout. Opens its closest working tree.").clicked(){
                        self.browse_git_tree();
                        self.show_open_popup=false;
                    }
                    if ui.button("Open folder").clicked(){
                        self.browse_folder();
                        self.show_open_popup=false;
                    }
                });
                ui.weak("Choose a local checkout or enter a folder path below.");
                if let Some(reason)=&self.error{ui.colored_label(theme::warning(),reason);}

                ui.add_space(theme::space_2());
                let resp = ui.text_edit_singleline(&mut self.repo_input);
                // The advertised keyboard flow (type a path, hit ↵) needs the
                // field focused: without this, ↵ dead-ended (lost_focus never
                // became true because focus was never given).
                if !resp.lost_focus() && !ui.ctx().egui_wants_keyboard_input(){resp.request_focus();}
                let go = (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.button("Open repository").clicked();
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
        self.show_open_popup &= open;
        if let Some(path) = chosen {
            self.repo_input = path.to_string_lossy().to_string();
            self.start_indexing(path);
            self.show_open_popup = false;
        }
    }

    fn open_panel(&mut self, ctx: &egui::Context, tab: sidebar::Tab) {
        self.workspace.page = Page::Explore;
        self.atlas.expanded = false;
        if self.mode == Mode::Atlas && ctx.viewport_rect().width() < 1050. {
            self.workspace.inspector = false;
        }
        self.sidebar_tab = tab;
        self.show_sidebar = true;
        self.search_focus = tab == sidebar::Tab::Search;
    }

    /// Commands depend on the current selection. Source matches only change
    /// when the query changes or a new index is adopted.
    fn palette_matches(&mut self) -> Vec<PaletteAction> {
        let query = self.palette_query.trim();
        let q = query.to_lowercase();
        if let Some(term) = q.strip_prefix("here:") {
            let (Some(idx), Some(path)) = (&self.index, &self.open_file) else {
                return Vec::new();
            };
            let key = format!("{q}\0{path}");
            if let Some((_, rows)) = self.palette_sources.as_ref().filter(|(p, _)| p == &key) {
                return rows.clone();
            }
            let rows: Vec<_> = idx
                .symbols
                .iter()
                .filter(|s| &s.file == path && s.name.to_lowercase().contains(term.trim()))
                .take(20)
                .map(|s| PaletteAction {
                    label: format!("{} · {}:{}", s.name, s.file, s.start_line),
                    hint: "Current file",
                    kind: PaletteKind::Source(Selection::Symbol(s.id.clone())),
                })
                .collect();
            self.palette_sources = Some((key, rows.clone()));
            return rows;
        }
        let mut actions: Vec<_> = palette_actions(self)
            .into_iter()
            .filter(|a| {
                q.is_empty()
                    || a.label.to_lowercase().contains(&q)
                    || a.hint.to_lowercase().contains(&q)
            })
            .collect();
        if let Some(index) = self.index.as_ref().filter(|_| !query.is_empty()) {
            if self
                .palette_sources
                .as_ref()
                .is_none_or(|(prev, _)| prev != query)
            {
                self.palette_sources = Some((query.into(), source_actions(index, query)));
            }
            if let Some((_, matches)) = &self.palette_sources {
                actions.extend_from_slice(matches);
            }
        }
        actions
    }

    /// Ctrl+K command palette (Hick's-law overflow valve; recognition over recall).
    fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.show_command_palette {
            self.palette_sources = None;
            return;
        }
        let mut run: Option<crate::app::PaletteAction> = None;
        let width = (ctx.viewport_rect().width() * 0.9).min(540.0);
        // A modal, not a floating Window: the backdrop blocks clicks from
        // reaching the tree/canvas behind it, so dismissing the palette never
        // also selects whatever was underneath the pointer.
        let modal = egui::Modal::new(egui::Id::unique("command-palette"))
            .backdrop_color(egui::Color32::from_black_alpha(48))
            .show(ctx, |ui| {
                ui.set_width(width);
                let edit = egui::TextEdit::singleline(&mut self.palette_query)
                    .hint_text("Search commands, symbols and files or type here:");
                let resp = ui.add(edit).accessible_name("Command palette");
                // Ctrl+K used to open a palette you had to CLICK into before
                // you could type — keyboard-only use was impossible.
                resp.request_focus();
                if resp.changed() {
                    self.palette_cursor = 0;
                }
                let actions = self.palette_matches();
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
                egui::ScrollArea::vertical()
                    .max_height(ctx.viewport_rect().height() * 0.62)
                    .show(ui, |ui| {
                        for (idx, action) in actions.iter().enumerate() {
                            let selected = idx == self.palette_cursor;
                            let text = if action.hint.is_empty() {
                                action.label.to_string()
                            } else {
                                format!("{}    ({})", action.label, action.hint)
                            };
                            let label = ui.selectable_label(selected, text);
                            if selected && (up + down > 0 || resp.changed()) {
                                label.scroll_to_me(None);
                            }
                            if label.clicked() {
                                run = Some(action.clone());
                            }
                        }
                    });
                if actions.is_empty() {
                    if self
                        .palette_query
                        .trim()
                        .to_lowercase()
                        .starts_with("here:")
                    {
                        ui.weak("Open an indexed file or try another symbol in this file.");
                    } else {
                        ui.weak("No matching commands, symbols or files.");
                    }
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
                PaletteKind::Source(selection) => {
                    self.reader.editing = false;
                    self.select(selection);
                    self.set_mode(Mode::Text);
                }
                PaletteKind::InspectSelection => self.workspace.show_selection = true,
                PaletteKind::ModeAtlas => self.set_mode(Mode::Atlas),
                PaletteKind::ModeText => self.set_mode(Mode::Text),
                PaletteKind::ModeGraph => self.set_mode(Mode::Graph),
                PaletteKind::ModeFlow => self.set_mode(Mode::Flow),
                PaletteKind::ModeDiagrams => self.set_mode(Mode::Diagrams),
                PaletteKind::ModeRead => self.set_mode(Mode::Read),
                PaletteKind::Destination(page, source) => workspace::navigate(self, page, source),
                PaletteKind::Panel(tab) => self.open_panel(ctx, tab),
                PaletteKind::QuickOpen => {
                    self.show_quick_open = true;
                    self.quick_open_query.clear();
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
                            (
                                "Alt+Left / Right",
                                "Back or forward through this repository",
                            ),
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

    fn confirm_window_close(&mut self, ctx: &egui::Context) {
        let modal = egui::Modal::new(egui::Id::unique("quit-unsaved")).show(ctx, |ui| {
            ui.heading("Quit RepoWalk?");
            let count = self.dirty_edits.len();
            let files = if count == 1 { "file" } else { "files" };
            ui.label(format!(
                "Quitting will discard unsaved edits in {count} {files}."
            ));
            ui.horizontal(|ui| {
                let keep = ui.button("Keep editing").clicked();
                let discard = ui.button("Discard edits and quit").clicked();
                (keep, discard)
            })
            .inner
        });
        let (keep, discard) = modal.inner;
        if discard {
            // Leave the buffers intact until the OS actually closes the window.
            self.window_close = WindowClose::Confirmed;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if keep || modal.should_close() {
            self.window_close = WindowClose::Idle;
        }
    }

    fn confirm_repository_switch(&mut self, ctx: &egui::Context) {
        let Some(repo) = self.repository_open.pending_discard_path() else {
            return;
        };
        let modal = egui::Modal::new(egui::Id::unique("switch-repository")).show(ctx, |ui| {
            ui.heading("Switch repositories?");
            ui.label(format!(
                "Opening {} will discard unsaved edits in {} files.",
                repo.display(),
                self.dirty_edits.len()
            ));
            ui.horizontal(|ui| {
                let keep = ui.button("Keep editing").clicked();
                let discard = ui.button("Discard edits and switch").clicked();
                (keep, discard)
            })
            .inner
        });
        let (keep, discard) = modal.inner;
        if discard {
            if let Some((repo, result)) = self.repository_open.confirm_discard() {
                self.finish_open(repo, *result);
            }
        } else if keep || modal.should_close() {
            self.repository_open.cancel();
        }
    }

    /// Centered progress overlay while indexing (feedback principle).
    fn progress_overlay(&mut self, ui: &egui::Ui) {
        // No repository has been opened yet: there is no indexing run to report,
        // so don't float a ghost "learning…" spinner over the open-repo card.
        let Some(progress) = self.indexing_progress() else {
            return;
        };
        let repowalk_core::learn::LearnProgress {
            done,
            total,
            phase,
            variables,
            cfgs,
            ..
        } = progress;
        egui::Area::new(egui::Id::unique("progress-overlay"))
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
                    if ui.button("Cancel opening").clicked() {
                        self.repository_open.cancel();
                        self.status.clear();
                    }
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
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // eframe also handles native close requests during logic-only frames.
        if !self.dirty_edits.is_empty()
            && self.window_close != WindowClose::Confirmed
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_close = WindowClose::Confirming;
            ctx.request_repaint();
        }
    }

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
                format!("{name} — RepoWalk")
            }
            None => "RepoWalk".to_string(),
        };
        let current_title = ctx.input(|i| i.viewport().title.clone());
        if current_title.as_deref() != Some(want_title.as_str()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(want_title));
        }

        self.poll_progress();
        // U1: keep the persisted graph layout in sync with the live view.
        self.graph_layout = crate::graph::render::load_state(&ctx).layout;
        self.adopt_folder_pick();
        if self.window_close == WindowClose::Idle {
            self.handle_keyboard(&ctx);
        } else {
            ui.disable();
        }
        self.consume_screenshot_event();
        self.maybe_autoshot(&ctx);

        // Top toolbar strip (the VS Code title/menu row).
        egui::Frame::new()
            .fill(theme::surface_e0())
            .stroke(egui::Stroke::new(1., theme::border_strong()))
            .inner_margin(egui::Margin::symmetric(
                theme::space_3() as i8,
                theme::space_2() as i8,
            ))
            .show(ui, |ui| {
                ui.set_min_height(theme::TOOLBAR_HEIGHT - theme::space_4());
                self.toolbar(ui);
                if self.index.is_some()
                    && self.workspace.page == Page::Explore
                    && !matches!(self.mode, Mode::Text | Mode::Read)
                {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::space_1();
                        ui.spacing_mut().button_padding.x = theme::space_2();
                        self.lenses(ui);
                        ui.separator();
                        workspace::explore_tools(ui, self);
                    });
                }
            });

        egui::Panel::bottom("status")
            .resizable(false)
            .exact_size(theme::STATUS_BAR_HEIGHT)
            .frame(
                egui::Frame::new()
                    .fill(theme::surface_e0())
                    .inner_margin(egui::Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| self.status_bar(ui));
        if self.index.is_some()
            && self.workspace.page == Page::Explore
            && !(self.mode == Mode::Atlas && self.atlas.expanded)
        {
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

            if self.show_sidebar
                && !(self.mode == Mode::Atlas
                    && self.workspace.inspector
                    && ctx.viewport_rect().width() < 1050.)
            {
                let screen_w = ctx.viewport_rect().width();
                let max_side =
                    (screen_w * 0.55).clamp(theme::SIDEBAR_MIN + 40.0, theme::SIDEBAR_MAX);
                egui::Panel::left("sidebar")
                    .resizable(true)
                    .frame(
                        egui::Frame::new()
                            .fill(theme::surface_e0())
                            .stroke(egui::Stroke::new(1., theme::border_strong()))
                            .inner_margin(theme::space_2()),
                    )
                    .default_size(theme::SIDEBAR_DEFAULT)
                    .min_size(theme::SIDEBAR_MIN)
                    .max_size(max_side)
                    .show(ui, |ui| {
                        ui.add_space(theme::space_1());
                        sidebar::ui(ui, self);
                    });
            }
            crate::atlas::inspector::panel(ui, self);
        }
        // Central pane: tab strip → breadcrumbs → the active document view.
        let mode = self.mode;
        egui::CentralPanel::default().show(ui, |ui| {
            if self.index.is_none() {
                if self.repository_open.progress().is_none() {
                    text::open_repository(ui, self);
                }
                return;
            }
            if self.workspace.page != Page::Explore {
                workspace::body(ui, self);
                return;
            }
            if mode == Mode::Atlas {
                egui::Frame::new()
                    .inner_margin(if ui.available_width() > 680. {
                        theme::space_3() as i8
                    } else {
                        0
                    })
                    .show(ui, |ui| crate::atlas::ui(ui, self));
                return;
            }
            // While reading diagrams, the active tab keeps the sub-tab truthful.
            if mode == Mode::Diagrams {
                let diagrams_tab = self.diagrams.tab;
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    tab.diagrams = diagrams_tab;
                }
            }
            if self.tabs.len() > 1 || self.tabs.first().is_some_and(|t| t.file.is_some()) {
                tabs::tab_strip(ui, self);
            }
            if matches!(mode, Mode::Read | Mode::Text) {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), theme::BREADCRUMB_HEIGHT),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add_space(theme::space_3());
                        tabs::breadcrumbs(ui, self);
                    },
                );
                theme::separator(ui);
            }
            match mode {
                Mode::Atlas => unreachable!(),
                Mode::Text => text::ui(ui, self),
                Mode::Graph => graph::ui(ui, self),
                Mode::Flow => flow::ui(&ctx, ui, self),
                Mode::Diagrams => diagrams::ui(ui, self),
                Mode::Read => read::ui(ui, self),
            }
        });

        // Suspend other dialogs rather than sharing the discard action or
        // Escape with a pending tab close or repository switch.
        if self.window_close != WindowClose::Idle {
            if self.window_close == WindowClose::Confirming {
                self.confirm_window_close(&ctx);
            }
            return;
        }

        // Overlays.
        workspace::selection::window(&ctx, self);
        crate::atlas::evidence::window(&ctx, self);
        if let Some((file, line)) = self.atlas.assistant.window(&ctx) {
            self.select(Selection::File(file));
            self.set_mode(Mode::Text);
            self.jump_line = Some(line);
        }
        self.open_popup(&ctx);
        self.command_palette(&ctx);
        self.shortcuts_window(&ctx);
        self.discard_edits_confirm(&ctx);
        quick_open::ui(ui, self);
        self.progress_overlay(ui);
        self.confirm_repository_switch(&ctx);
        workspace::history::record(self, &ctx);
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
            reduce_motion: theme::reduced_motion(),
        };
        eframe::set_value(storage, SESSION_KEY, &session);
        self.workspace.remember(&self.atlas);
        self.workspace
            .save(storage, text::reader::trail::Mark::last_read(self));
    }
}

// ── Toolbar helpers ─────────────────────────────────────────────────────────

/// The activity bar (B5-04): one monogram button per side panel, stacked
/// vertically; the active one gets the accent border on its left edge, the way
/// VS Code highlights the icon column.
fn activity_bar(app: &mut App, ui: &mut egui::Ui) {
    let items = [
        (sidebar::Tab::Onboard, icons::GRAPH, "Overview and Repo 101"),
        (sidebar::Tab::Explorer, icons::FILES, "Explorer"),
        (sidebar::Tab::Search, icons::SEARCH, "Search"),
        (sidebar::Tab::Map, icons::MAP, "Map"),
        (sidebar::Tab::Usage, icons::USAGE, "Usage"),
        (sidebar::Tab::Health, icons::HEALTH, "Health"),
        (sidebar::Tab::Notes, icons::NOTES, "Notes"),
    ];
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::space_2();
        for (tab, icon, name) in items {
            let active = app.show_sidebar && app.sidebar_tab == tab;
            let size = egui::Vec2::splat(theme::ACTIVITY_BAR_WIDTH - theme::space_2());
            let (_, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            let resp = resp.on_hover_text(format!(
                "{name} panel{}",
                if active {
                    " — click again to close"
                } else {
                    ""
                }
            ));
            if active || resp.hovered() {
                ui.painter().rect_filled(
                    resp.rect,
                    6,
                    if active {
                        theme::surface_selected()
                    } else {
                        theme::surface_hover()
                    },
                );
            }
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
    let resp = ui.add(
        egui::Button::new(text)
            .frame_when_inactive(active)
            .selected(active),
    );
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
    InspectSelection,
    Source(Selection),
    ModeAtlas,
    ModeText,
    ModeGraph,
    ModeFlow,
    ModeDiagrams,
    ModeRead,
    Destination(Page, bool),
    Panel(sidebar::Tab),
    QuickOpen,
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

fn source_actions(idx: &Index, query: &str) -> Vec<PaletteAction> {
    use crate::search_rows::Row;
    crate::search_rows::query_rows(idx, query, false)
        .0
        .into_iter()
        .map(|row| {
            let (label, hint) = match &row {
                Row::Hit(hit, None) => (hit.path.clone(), "File"),
                Row::Hit(_, Some(s)) | Row::Symbol(s, _) => (
                    format!("{} · {}:{}", s.name, s.file, s.start_line),
                    "Symbol",
                ),
            };
            PaletteAction {
                label,
                hint,
                kind: PaletteKind::Source(row.selection()),
            }
        })
        .collect()
}

fn palette_actions(app: &App) -> Vec<PaletteAction> {
    let mut actions = vec![
        PaletteAction {
            label: "Inspect current selection".into(),
            hint: "",
            kind: PaletteKind::InspectSelection,
        },
        PaletteAction {
            label: "Explore dependencies in Atlas".into(),
            hint: "",
            kind: PaletteKind::ModeAtlas,
        },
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
            kind: PaletteKind::Panel(sidebar::Tab::Usage),
        },
        PaletteAction {
            label: "Show Explorer".to_string(),
            hint: "Ctrl+B to toggle the sidebar",
            kind: PaletteKind::Panel(sidebar::Tab::Explorer),
        },
        PaletteAction {
            label: "Show search panel".to_string(),
            hint: "/ · Focus search",
            kind: PaletteKind::Panel(sidebar::Tab::Search),
        },
        PaletteAction {
            label: "Show repository health panel".to_string(),
            hint: "",
            kind: PaletteKind::Panel(sidebar::Tab::Health),
        },
        PaletteAction {
            label: "Show notes panel".to_string(),
            hint: "",
            kind: PaletteKind::Panel(sidebar::Tab::Notes),
        },
        PaletteAction {
            label: "Show Repo 101 (onboarding)".to_string(),
            hint: "",
            kind: PaletteKind::Panel(sidebar::Tab::Onboard),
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
    if app.index.is_some() {
        for (page, label, hint) in workspace::DESTINATIONS.into_iter().rev() {
            actions.insert(
                0,
                PaletteAction {
                    label: format!("Go to {label}"),
                    hint,
                    kind: PaletteKind::Destination(page, label == "Code"),
                },
            );
        }
    }
    actions
}

#[cfg(test)]
#[path = "shell_probe.rs"]
mod shell_probe;

#[cfg(test)]
#[path = "session_resume_probe.rs"]
mod session_resume_probe;
