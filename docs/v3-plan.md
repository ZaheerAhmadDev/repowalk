# repowalk v3 — UX hardening wave (branch `main`)

Approved scope: **U1–U4** (four UX enhancements, chosen from the v2 post-release
exploration). Owner of this doc: main agent. Companion docs: `docs/v2-plan.md`
(shipped F1–F15), `README.md` §Roadmap. Board cards: one per spec, prefixed U.

## Context

v2.0 shipped the complete understanding suite; the B5 batch added the VS Code-style
shell (tab strip, breadcrumbs, Ctrl+P quick open, Explorer sidebar). What remains
is friction the tool imposes on its own users: every launch forgets the last repo,
the open tabs and the chosen theme; reading one file still means visiting four
separate views; search cannot do regex or call-sites and cannot jump into the
graph; the layered graph cannot be explored cluster-by-cluster. This wave closes
those four gaps. All four were already promised in `README.md` §Roadmap or left
half-shipped by the v2 F-specs (F11/F12/F13 partials).

Non-negotiable guardrails (unchanged from v2): no AI/LLM summaries, no network,
no refactoring/editing automation, no git churn/diff/watch modes, no Tauri/web
port, `index.json` and CLI `--json` payload contracts stay byte-compatible.

---

### U1 — Session persistence + display polish (F11/F13 partial ships)

> **Status:** repo/tabs/theme/graph-layout restore, recent-repos list, and the
> comfortable/compact density toggle are shipped. The font-scale token remains.

Problem: `crates/gui/src/app.rs` implements `eframe::App` with no `save` hook and
no restore path in `App::new`; `theme.rs:263` re-applies `ThemeMode::Dark` on every
launch. A returning reader must re-open the repo, re-open tabs, and re-set the
theme every single time — the exact "cold start" friction the landing page claims
repowalk removes for new hires.

User story: "I close repowalk on Tuesday mid-read; Wednesday it opens on the same
repo, same tabs, same theme, where I left off — and if I want a different repo, my
last five are one click away."

Implementation notes:

- Persistence via eframe storage: enable the `persistence` feature of `eframe`,
  implement `eframe::App::save` on `App`, serialize a small `SessionState`
  (ron or JSON via the GUI's existing deps — do not add serde to `repowalk-core`,
  this is a GUI-only struct). Restore in `App::new(cc)` before first frame.
- What to persist: last repo path, recent-repos list (max ~8), open `TabView`
  list + active tab (fields already exist on `TabView`, `crates/gui/src/tabs.rs`),
  `ThemeMode`, graph layout toggle (force/layered), density setting (below).
- Reopening the last repo reuses the existing async pipeline: `App::start_indexing`
  (`app.rs:193`) + progress overlay + `poll_progress` — never block the frame.
- Recent-repos list rendered inside the existing "Open repository" window
  (`app.rs:1172`); entries invoke the same adopt path as the folder picker
  (`folder_pick` mpsc, `app.rs:90`).
- Display polish (F13): density toggle (comfortable/compact) and font scale as
  theme tokens in `crates/gui/src/theme.rs`, consumed by `crates/gui/src/ui_kit.rs`;
  the token system already carries spacing constants (`SPACE_2/3/4`) — parameterize
  instead of adding parallel constants. Persist the chosen density in `SessionState`.

- **Accept 1:** launch → open repo, open 2 file tabs + a Diagrams tab, switch to
  Light, quit, relaunch: repo reopens (with visible indexing progress), tabs and
  active tab restored, theme Light, layout toggle as left.
- **Accept 2:** deleting the persisted session (or a repo path that no longer
  exists) degrades to today's behavior with no panic and no error dialog loop.
- **Accept 3:** `cargo test` green; a kittest GUI test round-trips
  save/restore of `SessionState` (repo path, tabs, theme).

### U2 — "Explain this file" reading view (README roadmap item)

> **Status:** shipped as `Mode::Read` (`crates/gui/src/read.rs`): header with
> symbols/signatures + cached-metrics health verdict, source-order reading path,
> selected-symbol Explain body, resolved/name-only usage strip, and CFG/Types/
> Flow/source jumps. `Ctrl+E`, the toolbar **Read** segment and the palette entry
> open it; two kittest tests cover the sections and the CFG cross-link.

Problem: understanding one file today means consulting four separate surfaces —
tour steps (`crates/core/src/tour.rs`), explain cards (`crates/gui/src/explain.rs`),
usage/refs panels (`crates/gui/src/usage/`), and the CFG/types diagrams
(`crates/gui/src/diagrams/`). The README promised a single stitched reading view.

User story: "I open `src/auth/middleware.rs` and one view tells me what it is,
what it does, who uses it, and how its logic flows — without me assembling that
story from four panels."

Implementation notes:

- New `Mode::Read` in `crates/gui/src/app.rs` (plus `tabs.rs` title "Reading
  view"), opened per file via the palette, a toolbar button, and a `?`-listed
  shortcut (suggest `Ctrl+E` after checking it is unused).
- The view stitches, top to bottom, reusing existing data only — **no new
  analysis passes**:
  1. Header: file's symbols with one-line signatures + the file's health verdict
     (reuse the health panel's data path, `crates/gui/src/health/mod.rs`).
  2. Reading order: the file's tour steps (`tour::tour` output already orders
     symbols for reading).
  3. For the selected symbol: explain card content (`explain.rs` — callers,
     callees, nested).
  4. Usage strip: resolved vs name-only references (same split the CLI `refs`
     command shows, backed by the usage index).
  5. Footer links: "open CFG", "open Types", "open Flow for this file" — jump
     via the existing mode-switch machinery.
- Cross-links are clickable and selection-synced through `App::Selection`
  (`app.rs`), the same mechanism the graph and text views already share.

- **Accept 1:** for any parsed file, the view renders all five sections without
  recomputing analysis (served from the adopted index, same revision).
- **Accept 2:** every cross-link lands on the right target (CFG of the selected
  symbol, not of file's first function).
- **Accept 3:** palette entry `Reading view for <file>` and a shortcuts-overlay
  row exist; `cargo test` green with a kittest smoke test opening the view.

### U3 — Search upgrades: regex, call-sites, search→graph focus (F12 partial ships)

> **Status:** implemented. Search matches symbol names and paths, and Quick
> Open matches paths. Both regex modes fall back to literal matching for
> invalid patterns. Search results offer graph focus and symbol call sites.
> `repowalk find --json` emits the ranked hits.

Problem: quick open (`crates/gui/src/quick_open.rs`) does literal file/symbol
matching only. F12 promised regex mode, call-site search, and search-to-graph
focus; none shipped. The data for call-sites already exists (`refs.rs`
`references_for_symbol`; resolved vs name-only split kept honest).

User story: "I search `fetch_\w+_handler` or *who calls* `publish_event`, click
the hit, and the graph view focuses that node — search is the steering wheel."

Implementation notes:

- Regex mode: a toggle in quick open (and a `.*` suffix hint); invalid regex
  degrades to literal with an inline note, never an error dialog. Case rules
  follow the existing quick-open behavior.
- Call-site search: new palette verb (`calls of <symbol>`) or a search-kind
  dropdown — backed by `references_for_symbol` / `references_ex`, showing
  `path:line` + resolved/name-only badges, exactly the CLI `refs` split.
- Search→graph focus: a hit carries its symbol id through `App::Selection`;
  switching to Graph mode centers the camera on that node and pulses it once
  (camera work in `crates/gui/src/graph/render.rs`, selection sync in
  `graph/interaction.rs`). Works for both call-graph and layered layouts.
- CLI parity (cheap): add `--json` to `find` (`crates/cli/src/commands/find.rs`)
  using the existing hand-rolled `json.rs` helpers — contract addition only,
  byte-compatible for existing consumers.

- **Accept 1:** regex search on a fixture returns the expected hit set; an
  invalid pattern falls back to literal with a visible note.
- **Accept 2:** call-site search for a symbol with N resolved + M name-only
  callers shows the same N/M split as `repowalk refs <symbol> --json`.
- **Accept 3:** clicking a graph-capable hit focuses its node in Graph mode
  (both layouts); `cargo test` + kittest round-trip green.

### U4 — Graph focus-zoom into clusters + breadcrumbs (README roadmap item)

> **Status:** implemented. A layered cluster click or the folder picker scopes
> and refits the graph. Breadcrumbs move up the directory tree while preserving
> manual filters, including edge kind and language.

Problem: the layered layout draws the whole repo; on a large repo the reader
cannot drill into one module cluster and back out. The README's first "next"
item promises cluster focus + breadcrumbs.

User story: "I click the `auth` cluster → the graph zooms to just that cluster
with a breadcrumb `repo / auth`; I click `repo` in the crumb → back to the full
graph."

Implementation notes:

- Reuse the existing path filter machinery in `crates/gui/src/graph/filter.rs`
  (filter-by-path already shipped in B5) — cluster focus is a path filter driven
  by a click, not a text field.
- Cluster click handling in `graph/interaction.rs`; camera zoom-to-fit of the
  focused subgraph in `graph/render.rs` (a `camera_fit_to` helper if one does
  not exist yet).
- In-graph breadcrumb bar (repo ▸ module ▸ submodule) rendered as a thin strip
  above the graph canvas; each crumb is a filter level; repo crumb = clear
  filter. Keep the existing text-filter UI working alongside — focus composes
  with, not replaces, manual filters.
- Non-goal guardrail: no hierarchical edge bundling (deferred in
  `docs/RESEARCH.md`), no new layout algorithm.

- **Accept 1:** clicking a module cluster in layered layout filters to its
  subgraph and fits the camera; the breadcrumb shows the walked path.
- **Accept 2:** each crumb click narrows/widens exactly one level; the repo
  crumb restores the unfiltered graph.
- **Accept 3:** focus composes with edge-kind and language filters (intersection,
  no surprise resets); kittest test drives focus in and back out.

---

## Deferred on purpose (candidates for a later wave)

- **syntect-grade syntax highlighting + gutter caller markers** (README roadmap
  item, largest effort — needs a highlighting dependency decision; `egui`'s
  built-in highlighter is not syntect-grade).
- **Go analyzer completion**: `crates/core/src/analyze/go.rs` (242 lines) has no
  variables, fields, type edges, or inheritance — a parity gap vs Rust/Python/TS
  (`analyze/{rust,python,ts}.rs` are 1.4k–1.6k lines each). Also no Go/JS
  entrypoint heuristic in `walk::is_entrypoint`.
- **CLI surfaces for already-computed data** (each is a small, isolated job):
  per-module complexity roll-up (`metrics.rs::compute_v2`, currently GUI-only);
  a real unused-variables list with file:line (the markdown report prints only a
  count); `metrics::god_files` v2 reasons in `map`'s health line (v1 LOC-only
  rule there today); the dead `types.rs::TypeGraph` wrapper (delete it or use it).
- **Error-message fix**: `crates/cli/src/commands/artifacts.rs:58` advises
  `repowalk map` to produce the missing analysis — but `map` runs the index-only
  pipeline and never writes `analysis.json`; point at a learn-backed command
  (e.g. `repowalk report`).

## Appendix — doc debt found during exploration (fix in a docs pass)

- `docs/site/index.html` (marketing page) advertises things that do not exist:
  `pip install` / `brew install` / published `cargo install` (reality: build
  from source), `--offline`, `--dry-run`, `--format json`, `tour --entry`,
  `find --symbol`, `flow --from X --to Y` (actual: positional A B),
  `report --out`, `complexity --threshold`, a "0/1/2 exit-code" scheme (actual:
  0/nonzero), GUI shortcuts that contradict the real shortcut overlay, "MSRV
  1.75+" (actual: `rust-version = "1.95"`), "native file watching" (an explicit
  non-goal), and a fictional 2024 release timeline (real: v0.1.0 2026-10-13 →
  v2.0.0 2026-10-16 per `CHANGELOG.md`).
- Binary naming split: `README.md` says `target/release/repowalk`; the crates
  build `repowalk-cli` and `repowalk-gui` (`site/index.html` has the latter
  right). Pick one and align README + site.
- `docs/architecture.md` still documents Go as unsupported/"not analyzed";
  Go parsing shipped (`analyze/go.rs`) but partial — describe it honestly as
  partial.
