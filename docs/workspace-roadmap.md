# RepoWalk workspace roadmap and agent handoff

## Resume here

- Task `RW-WORKSPACE` · branch `revamp/visual-workspace` · baseline `e92d772` · status **complete**
- Current work **Complete · 52/52 checklist entries**. Review the [compatibility matrix](workspace-parity.md), [39 native screenshots](workspace-gallery.md) and [measurements](scale.md). Optional follow-up is profiling long frames in a release build and testing real provider quality. No merge or release requested.
- This file is the durable plan for the approved follow-up to Atlas. Read this section and the current phase first. Older v2/v3 exclusions of Git review and optional AI are superseded here. Existing shipped behavior is the compatibility baseline.
- Start with `git status -sb`, `git log -6 --oneline` and the task in `board/tasks/RW-WORKSPACE.json`. Preserve unrelated work. If interrupted mid-edit, inspect the diff and last checkpoint before restarting.
- Each ID below is a deliverable with an acceptance condition. [ ] means open, [x] means verified. Split partial tasks into smaller checkboxes. Commit small working slices. Update this section and append a checkpoint with evidence, limitations and the exact next action in each slice. Keep the board task open through phase 7. Never mark a goal complete on the strength of a design or screenshot.

## Resume on another machine

The active work is on [hassanraza-ai/repowalk, branch revamp/visual-workspace](https://github.com/hassanraza-ai/repowalk/tree/revamp/visual-workspace). For a fresh checkout use the commands below. For an existing checkout inspect uncommitted work before changing branches. Fetch and fast-forward where appropriate. Preserve unrelated changes and never force-push. The user requested pushing checkpoints to this branch and keeping this file current.

~~~sh
git clone --branch revamp/visual-workspace https://github.com/hassanraza-ai/repowalk.git
cd repowalk
git status -sb
git log -6 --oneline
~~~

Read `agent.md`, the workspace task and the Atlas skill. Use the [example generator and walkthrough](workspace-gallery.md) for UI checks. All required code, instructions and sample inputs are in Git. Earlier scratch directories and running processes are optional. After each verified slice, record the next step, evidence and limitations here, update the board task artifacts, commit and push. Confirm that `git ls-remote origin refs/heads/revamp/visual-workspace` matches `git rev-parse HEAD`.

## Product contract

Help a developer answer three questions independently of any model.

1. **How does this codebase work?** Start from the system, follow a feature, read the exact source.
2. **What changed?** Review a large patch, including AI-written code, without presuming who wrote it.
3. **What might break?** Understand incoming dependencies, uncertainty and tests before editing.

Local Rust desktop first. Keep navigation, tracing, evidence and exports usable offline with no account, provider or subscription. Preserve the CLI, JSON contracts and user state. No generic coding agent, automatic rewrites, sprawling IDE, ornamental 3D, mandatory cloud, unbounded graph dumps or unexplained scores. Optimize for a developer opening a large unfamiliar checkout. A million lines is a design target, not a measured result.

## 1 · Measure, simplify and preserve

- [x] **1A** Establish parity and performance baselines. Keep the existing warm benchmark. Add reproducible 1k, 10k and 100k file workloads, verify actual indexed counts, record cold and warm latency and peak memory with toolchain and workload details. Keep fixtures temporary. Record resource failures honestly.
- [x] **1B** Profile the hot path. Remove duplicate work using a shared core for GUI, CLI, exports and bounded assistant context. Compare before and after on the same input. Test deterministic ordering, cycles, ambiguity, missing data and stale state across repository changes.
- [x] **1C** Establish budgets for startup, indexing, memory and interaction latency from measurements. Time GUI adoption and frame work separately from CLI indexing. Track regressions with repeatable checks. Exercise a realistic connected repository alongside synthetic ones.
- [x] **1D.1** Share the full virtualized tour list in Atlas and Map. Cover selection beyond the first twenty files, keyboard navigation, pointer clicks and switching repositories.
- [x] **1D** Incrementally reindex edits, additions, renames and deletions. Recompute affected dependents. Match a clean rebuild byte for byte. Handle stale indexes, cancellation and recovery. Keep analysis off the UI thread, lazy-load expensive queries and virtualize visible rows and nodes.
- [x] **1E** Protect feature parity before replacing any view. Cover every row of the migration table and persistent data with tests. Reuse one visualization engine and shared selection where possible. Keep optional integrations isolated. Measure dependency, binary and memory impact before adding libraries.

## 2 · One coherent workspace

- [x] **2A.1** Add Overview, Explore, Health and Saved with the existing document tools under Explore. Exercise the project switcher and old view transitions.
- [x] **2C.1** Add a resizable source inspector, symbol-to-line and line-to-symbol focus, backward and forward navigation and pinned maps with saved filters.
- [x] **2A** Organize primary navigation as Overview, Explore, Changes, Health and Saved. Give each a real destination before enabling it. Keep project switcher, universal search, command palette, history, breadcrumbs and local indexing status accessible. Remember layout and recover gracefully from old sessions.
- [x] **2B** Build a useful opening overview. Explain the likely purpose with evidence or show unknown. Show entry points, major components and communication, business logic candidates, complex or tightly coupled areas and an ordered first read. Each answer opens supporting source or a map. Handle empty, unsupported and partially indexed checkouts.
- [x] **2C.2** Add summary, source, neighbors, impact, run and optional Ask to the resizable inspector.
- [x] **2C** Make Atlas the main canvas. Add collapsible, resizable panels and distraction-free canvas mode. The inspector shows summary, used by, uses, impact, source and optional Ask. Selection survives view changes and back navigation. Preserve unsaved edits.
- [x] **2D.1** Expose interface scale independently of the map camera and persist reduced motion across theme changes and restarts.
- [x] **2D** Apply consistent type scale, spacing, hierarchy, both themes, compact density and font scaling. Give responsibilities distinct icons and accessible text. Reveal labels and advanced controls on demand. Support keyboard, focus, narrow windows and reduced motion. Use smooth transitions that preserve position. Check legibility on real screenshots.
- [x] **2E** Unify search across files, symbols, dependencies, relationships, routes and config as providers become available. Keep regex, quick open, usage, call sites, action search and keyboard jumps. Rank deterministically and explain matches.

| Existing surfaces | Destination and parity check |
| --- | --- |
| Atlas + Graph | Explore canvas with focus, force/layered layouts, folder scopes, filters and full neighbor lists |
| Flow + Diagrams | Contextual lenses with A to B, waves, feature, control flow, types, modules, directory and file links |
| Text + Read | Synchronized source and adjustable explanation, variables, references, syntax, tabs, edit/save/discard and notes |
| Repo 101 + Tour | Overview with a guided reading path and reasons per stop |
| Search + quick open + commands | Shared search and shortcuts with direct modes preserved |
| Health + metrics + rules | Evidence-linked Health with existing CLI checks and exit behavior |
| Separate dialogs and repeated controls | Inspector, contextual actions, history and persistent optional assistant |
| Sessions, themes, exports and CLI | Retain recents, settings, keyboard help, report/image/diagram exports and five-language compatibility |

## 3 · Navigate the architecture

- [x] **3A.1** Group nested packages using local manifests and display resolved versus inferred dependency counts and evidence.
- [x] **3A** Infer meaningful subsystems from directory, module and manifest evidence. Label heuristics. Group related nodes, route edges to limit overlap and expose counts, confidence and missing links. Test ambiguous names and cross-package boundaries.
- [x] **3B.1** Add bounded pan, pointer-centered zoom, detail levels, canvas-only mode and camera-aware history.
- [x] **3B** Add continuous pan and semantic zoom through repository → applications/services → modules/packages → files → classes/functions → variables/control flow → source. Skip unavailable levels. Preserve focus and camera position on drill-down and return. Bound rendering independently of index size.
- [x] **3C.2** Highlight visible source rows and count incoming call sites at declarations under map filters.
- [x] **3C** Synchronize canvas, source and inspector both ways. Select an edge to reveal the supporting line. Select source to focus its symbol. Keep caller markers and syntax legible. Guided walkthroughs explain each step, support back/next and resume.
- [x] **3D** Save bookmarks, maps, filters and investigations locally. Track explored areas and allow reset. Reopen against changed files without silently reassigning a missing symbol.

## 4 · Review changes and simulate impact

- [x] **4A** Read-only local Git comparisons for worktree, staged changes, commits, branches and a saved last-review baseline. Handle missing Git, first commit, detached HEAD, renames, deletes, untracked files, binary files, unusual names and non-repositories. Never alter the checkout. Explicitly label the selected range.
- [x] **4B.1** Align per-file definitions, imports and calls with synchronized scrolling, line evidence, changes-only mode and text plus color labels.
- [x] **4B.2** Build two independent in-memory dependency graphs from Git and compare links, cycle groups, lost callers, affected entry points and possible tests.
- [x] **4B** Diff indexed architecture and symbols. Show synchronized before/after maps with additions green, removals red, modifications amber, affected neighbors purple and unchanged context gray. Use icons and text too. Preserve camera alignment and allow consequences-only filtering.
- [x] **4C.1** Filter and step through changed files by folder or path. Flag newly repeated definitions and changed imports.
- [x] **4C.2** Show project comparison, changed cycles, definitions losing resolved calls, affected entry points and possible tests, with navigation to changed files.
- [x] **4C** Turn large patches into reviewable groups with counts, a guided tour, new dependencies, affected workflows, newly unreachable functions, possible duplicates, introduced cycles and associated tests. Link each claim to the diff and its evidence. Distinguish test association from observed coverage.
- [x] **4D** Simulate changing or removing a file or symbol without writing it. Extend reverse impact traversal with reasons, paths, depth, confidence and affected tests. Distinguish possible breakage from proven failures. Test indirect callers, cycles and removed definitions.

## 5 · Follow behavior and data

- [x] **5A.1** Resolve a local binding to its declaration and ordered read/write sites with reverse traversal and source links.
- [x] **5A.2** Follow one-hop Python assignments, direct positional arguments and returned bindings in both directions with source anchors.
- [x] **5A.3** Support simple typed signatures and positional JavaScript and TypeScript transfers. Count initializer reads and invalidate stale analysis caches.
- [x] **5A** Trace a value from origin through assignments, arguments, returns, transformations and storage. Show line-level evidence in both directions and explicit gaps at unsupported dynamic behavior.
- [x] **5B.1** Follow literal request and route matches through local named callbacks to indexed calls and storage.
- [x] **5B** Discover feature paths such as login, checkout and upload. Link UI triggers, routes, middleware, handlers, downstream services and storage. Keep alternative paths and uncertainty visible.
- [x] **5C.1** Opt-in syntax adapters for literal route and request paths and configuration, environment, flag and storage names. Keep defaults, queries and payloads out.
- [x] **5C** Add optional framework adapters for API routes, database models/tables/queries, configuration, environment variable names and feature flags. Avoid exposing secret values. Connect results to search and impact.
- [x] **5D.2** Filter potential tests with path witnesses and separate matched trace calls from unknown coverage.
- [x] **5D** Map tests to implementation via evidence and optional coverage data. Distinguish inferred association, measured execution and unknown. Validate adapters on small positive and negative fixtures.

## 6 · Explain with optional models

- [x] **6A.1** Add deterministic focus summaries, separate static links from unknown execution and show source anchors before any request.
- [x] **6A** Deliver deterministic templates for facts and explanations without a model. Label verified source facts, inferred relationships, AI interpretation and unknowns separately. Link claims to file, line and revision where possible. Never promote generated text into the index.
- [x] **6B.1** Limit default context to identifiers and structural facts. Provide cancel, timeout and locally validated links for citations.
- [x] **6B** Extend the existing explicit-send adapter into an optional persistent contextual panel. Small local models get bounded focused context. Larger hosted models may analyze cross-module design with consent. Preview editable data and destination, exclude secrets, support cancel, timeout, errors and offline fallback. Keep credentials and responses out of saved sessions.
- [x] **6C.1** Resolve offline question patterns to indexed symbols, binding references, journeys, impact, suggested reading and local Git history.
- [x] **6C** Let natural-language questions highlight evidence and start guided tours using validated read-only actions. Cover authentication, a click through checkout, why a function exists, removal impact, today’s changes, value origins and suggested reading. Reject unknown references. Test local and hosted protocols with stubs and verify zero sends before consent.

## 7 · Extend with evidence

- [x] **7A.1** Verify runtime import, unmatched sites, test labels and clickable source lines on a native checkout example.
- [x] **7A** Overlay opt-in runtime traces on static paths. Identify run, revision, observed calls and unobserved possibilities. Do not auto-execute a checkout.
- [x] **7B.1** Select a baseline or target from the latest 100 local commits touching this checkout.
- [x] **7B** Build a Git architecture timeline and multi-repository explorer for frontend, backend and services. Maintain stable project identities, revisions and evidence at boundaries.
- [x] **7C.1** Publish a repeatable Git review example, illustrative run and native screenshot walkthrough.
- [x] **7C** Generate navigable architecture documentation with source links, revision and uncertainty. Retain existing exports. Refresh the example gallery and walkthrough for shipped workflows.

## Verification and checkpoints

From the repository root run relevant focused checks first, then the full gates for merged slices.

~~~sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 -B scripts/test_ask.py
python3 -B -m unittest discover -s board/tests
cargo test -p repowalk-core --lib self_rule_over_this_repo_is_green -- --ignored
~~~

Use fixtures and RepoWalk’s own crates. For UI changes exercise wide/narrow screens, both themes, keyboard, reindex, switch repository, restore session and follow a link to source. Record what was actually verified and what remains. Keep generated workloads, caches, credentials and build outputs out of Git.

- **Plan checkpoint** · Baseline `e92d772`. Roadmap committed before implementation. No new behavior claimed.
- **1A, 1B** · See [measured workloads](scale.md) and `scripts/bench_scale.py`. Removed repeated full-path scans and import resolution from learn. Verified 1k/10k/100k, zero warm reanalysis, and parity on the archived crates snapshot. Release core tests passed (203 passed, 2 ignored). Core changes landed in `7b0afe4`. Combined checks are recorded below.
- **1C, 1D.1** · Run `python3 -B scripts/bench_scale.py --gui 10000` after the release CLI build. See [budgets and outliers](scale.md). Both tours share visible-row rendering. Atlas supports Previous, Next and J/K. The native app reached steps 21 and 22 of 105 in the archived 118-file crates project. Fixed filename click targets and low-contrast strong labels. Tested both themes at 1280 × 800 and a 760 × 480 headless tour with repository switch. The 10k debug probe measured 26 ms p95 with a 180 ms worst step. Investigate outliers before claiming smooth rendering.
- **Combined verification** · Locked offline workspace 504 passed, 4 ignored by default. Ran the opt-in GUI probe and release self-rule separately (zero findings). Formatting, strict all-target Clippy, 3 adapter tests and 23 board tests passed. Plan commit `3624b07` precedes all implementation. Broad navigation redesign, Git review, data tracing, AI expansion and phase 7 remain open.
- **1D** · Incremental parse reuse, full relinking, order-stable Rust analysis and cooperative cancellation landed. Warm/cold index and analysis parity tested after edits, addition, rename and deletion. A cancelled learn preserves prior analysis. Workspace 506 passed, strict Clippy green. Cancellation is checked between stages and analyzed files, so a running parse batch may finish. Rust invalidation is intentionally conservative for cross-file inheritance. Keep profiling real repositories.
- **2A.1 / 2C.1** · 507 workspace tests and strict Clippy green. Native 1280×800 overview and split inspector checked on crates. The new shell keeps the existing lenses and adds a full Health destination. Saved pins and visits persist by canonical project path in separate eframe storage. Pins with a missing or ambiguous symbol name are disabled. Overview uses top-level paths and source notes, not a semantic service classifier. Continue improving narrow layouts and persistence coverage.
- **4A** · Changes joins Overview, Explore, Health and Saved. Local Git comparison with name-status, selected source patch, symbol/import differences, stepped review, tracked HEAD bookmark and current-index impact jump. Verified staged, working, initial, detached, commits, branch, binary, rename, delete, nested paths and unchanged index on a disposable repo. 508 workspace tests and Clippy green. Requires Git, UTF-8 paths and local objects. Snapshot previews capped at 2 MiB per source and 4 MiB per patch. Review refresh is explicit. Worktree data can change between selection and refresh.
- **4D** · File and symbol impact show shortest paths, hop-level confidence and links to available source lines. Candidate test files use path conventions. Four Atlas data tests passed including cycles, deleted targets, sibling isolation, ambiguous links and exact-only filtering. The simulation concerns definitions present in the current index. Already deleted files need historical indexing for their former callers.
- **4B.1 / 4C.1 / 7B.1** · Added aligned local structure with static relation hints, possible duplicate counts, folder and path filters, next/previous within matches and a 100-commit history picker. Verified temp Git history and structure alignment. Native demo followed shipping/quote.py to a two-hop caller. 510 Rust tests passed and strict Clippy green. Replaced a missing arrow glyph with a word after inspection. Historical project-wide reachability and cycles remain open.
- **5C.1** · Reuse the bundled syntax parsers, limit each file to 2 MiB and the inventory to 50,000 names. Positive Python, Go, TypeScript and Rust fixture and negative comment, query string, default value and dynamic argument checks passed with cargo test -p repowalk-core --lib discover::. These are API patterns, not confirmed runtime handlers. No GUI entry point in this slice.
- **2E / 5A.1** · Find evidence opens via Overview, Search or Ctrl+P. Ranked search test passed, Clippy green. On the native 12-file example, Scan disk returned 5 signals across route, request, flag, environment and storage. Traced postage to two writes and one read, opened the supporting line and followed shipping impact to a possible test. Disk scans opt-in, latest results local to the active repository, first 300 shown. Source order describes references only. Value transfer across calls and dynamic dispatch still open.
- **6A.1 / 6B.1** · Model-free counts and reading suggestions, static anchors, bounded structural context with no raw docs, signatures or excerpts, provider cancellation, hard worker timeout and verified citation buttons. Updated README for current workflows. 513 Rust tests, strict Clippy, 3 Python provider stub tests and 23 board tests passed. No live provider contacted. User-provided text and identifiers may still be sensitive. A provider may receive data before cancellation. Broader question routing, persistent panel and revision labels remain open.
- **7A / 3C in progress** · Added memory-only JSON trace matching, run, supplied revision and optional test labels, observed counts on map and evidence, clickable edge dots. Formatting and strict Clippy passed. Full tests and self-rule launched, review logs before claiming verification. No native import verified yet. Revision is user-reported. Earlier verified slice 02fe958 passed 513 tests. Native gallery captures in /workspace/scratch/screens are drafts, update them after native checks.
- **7A, 7A.1, 7C.1** · Verified 514 workspace tests, 3 provider tests, 23 board checks, zero self-rule findings. Desktop import matched 3 sites and showed test and revision labels. Selecting the quote edge opened orders/checkout.py at the call. The trace is illustrative and relies on reported revision metadata. Duplicate, stale and malformed records are tested. Recreated all twelve files in a fresh checkout with identical contents. Screenshots and fixture now live in Git.
- **3B.1** · Added map drag, wheel zoom, percentage reset and compact and expanded node labels. Select a leaf to inspect its source. Back and Forward restore each location, section, camera and filters. Canvas only hides both side panels and Escape restores them. GUI 187 tests passed, strict Clippy green. Whole subsystem drill-down, variable and control flow integration remain open.
- **2A / 3D** · Project journals persist page, inspector, filters, lens, tour and camera with defaults for older data. Added safe fallback and warning for missing or ambiguous symbols. A native restart restored checkout.py, Calls, Inspector, 118% zoom and pin. Verified Escape restores panels, drag, scroll, reset and light theme. 188 GUI tests and strict Clippy passed, including moved, ambiguous, removed and project-switch cases. Navigation history stays in memory.
- **4B.2** · Added read-only Git blob batch parsing and independent resolution. Checked new cycle groups, lost callers, indirect test association, additions, deletes, staged vs disk, nested, initial and historical trees in disposable Git. Git index unchanged. Focused tests and strict workspace Clippy passed. Comparison has explicit 20k supported files, 128 MiB per tree, 2 MiB per file limits. No checkout execution. Static call loss cannot prove unreachability. UI wiring is next.
- **4C.2** · Compare architecture in Changes shows aligned, scrollable file links with filters, counts and evidence plus cycle groups, lost caller candidates and impacted entry/test files. Verified the 9 to 12 file demo, 10 links, 2 entry/test candidates and selection of the stock patch through main.py. 517 workspace tests, strict Clippy, Python gates and self-rule green before the final UI copy and split, then strict Clippy passed again. Aligned lists are not yet a node diagram. Historical path witnesses and definitive reachability remain open.
- **2B / 3A.1** · Overview now uses a short linked root README passage when available, otherwise a source note or explicit unknown. Nested manifests override top-level grouping. Shows exact and name-only counts separately, source and manifest access, reading order and complexity candidates. Native 129-file crates walkthrough and two new gallery images. 189 GUI tests passed including nested-package and ambiguous-link regression, strict Clippy passed after confidence label refinement. Heuristics do not prove business purpose, package ownership or runtime calls.
- **7C** · Shared Markdown report now includes section links, relative source anchors, local HEAD when available, explicit uncertainty and guided reading. CLI JSON unchanged. Removed obsolete duplicate complexity aggregates. Verified 39 source paths and lines plus recorded HEAD against the checkout fixture. 520 workspace tests, strict Clippy, 26 Python checks and zero self-rule findings. Source links are relative to the project root. HEAD is export metadata and does not identify unsaved changes.
- **5B.1** · Added Follow to disk discovery. Tested Python decorators, JS callbacks, alternative routes, cycles, storage and missing handlers. Native example followed `/checkout` to `place_order` at api.py line 7 and showed ambiguous reserve as a gap. See gallery. Paths are heuristics, HTTP methods and actual execution are unknown. Next add inspector tabs and source markers.
- **2C.2 / 3C.2 / 5D.2** · 522 Rust checks passed, strict Clippy clean after removing needless borrows. GUI probe exercises tabs, exact filter and canvas restore. Native checkout trace matched three sites. Screens in gallery. Syntax is per visible line up to 2 KiB, call markers respect filters, test paths are inferred and the trace only establishes reported calls. Also fixed request path whitespace and covered it with an assertion. Next add local question routing.
- **6C.1** · 524 Rust checks passed, fmt, strict Clippy, 3 adapter tests, 23 board tests, self-rule 0 findings. Native checks opened checkout callers and local commits since midnight. Refreshed result labels and captured gallery. This is a fixed grammar with search fallback. It requires explicit disk scan for routes and never sends prompts. Purpose is limited to source facts. Next check display scaling and reduced motion.
- **2D.1** · Native restart restored scale 130% and reduced motion, checked light mode at 150% and the map with a narrow inspector. Gallery has 24 screenshots. Zoom uses existing egui controls. Reduced motion covers widget transitions and search pulse, not force-layout computation. Rust 525 passed, strict Clippy, fmt, 3 adapter and 23 board tests green, self-rule 0 findings. Next implement bounded cross-function traces.
- **5A.2** · First Python Trace builds a bounded local transfer graph on a worker. Tested direct assignments, positional calls in assignment and return statements, direct returned variables, keyword and unknown gaps. Native checkout demo followed postage from shipping through checkout to receipt and back. Gallery now has 26 screens. 526 Rust checks plus self-rule (0 findings), fmt, strict Clippy, 3 adapter and 23 board tests green. Static, simple single-line Python only. Next cover typed parameters and JS/TS without guessing dynamic dataflow.
- **5A.3** · JS and TS fixtures passed direct assignments, argument and return transfers, with negative spread, destructuring and default parameter cases. Added simple typed Python support. Fixed missing initializer reads and bumped LEARN_REVISION to 5 for one cache refresh with no schema change. 528 Rust checks plus self-rule 0 findings, strict Clippy, fmt, 3 adapter and 23 board tests green. Dynamic targets, complex expressions, storage contents and branch execution remain unknown. Fresh clone of prior checkpoint included all 75 board artifacts and 26 example screenshots. Next work is 4B and 4C as above.
- **4B** · Added two synchronized file maps, changed context filter, searchable focus, paged slots and patch navigation alongside aligned symbol and link tables. Focused Git and camera tests and strict Clippy passed. Verified the checkout example showed the two new callers and the stock edge dropping from 2 to 1, followed to its patch. Enlarged initial map window. Next add path evidence and group tour.
- **4C** · Grouped guided tour, path/source evidence for links, cycles, former callers, entry points and tests. Git fixtures checked source sides, cycle membership, BFS and stale path refusal. Group tests and strict Clippy passed. Native 5-file review had 4 groups and a two-hop path from main.py:8 to stock. Imports without line data show the start of the file. Lost callers are candidates, never proof of dead code. Next cover UI triggers and storage models.
- **5B / 5C** · Native 12-file example followed a click to fetch, Python route, named handler, storage and ORM query. Adapter and journey tests cover JSX, DOM, Django, Prisma, SQLAlchemy, callback alternatives and omissions. Results are syntactic candidates. Unknown expressions and cross-file event bindings remain gaps. Next LCOV importer and inspector.
- **5D** · Added read-only, in-memory LCOV via Runtime → Line coverage, scoped to indexed files and symbol line ranges. Tests cover repeated counts, separate tests, zero hits, malformed data, path and range mismatches. Strict Clippy clean. Native demo loaded 2 files and showed zero hits at quote.py lines 10 and 13. Input revision must be checked by the reader. Next improve explanation and consent UX.
- **6A / 6B / 6C** · Added pinned, in-memory drafts alongside Atlas, revision and uncertainty labels, optional related module names, and rejection of credential-bearing endpoint URLs. GUI probes switched providers and changed prompts with zero sends. Both protocol stubs, citation and endpoint tests and strict Clippy passed. Native gallery shows a pinned draft surviving focus changes. Fixed local question grammar only. No real provider contacted. Next Git timeline and cross-project evidence.
- **7B** · Timeline reads eight bounded local Git snapshots. Services pairs literal paths between two to six canonical checkouts with independent revisions and pinned excerpts. Method, host and runtime routing remain unknown. Verified two routes, source and adjacent commit review in the native services demo. Gallery has both captures. 534 Rust tests plus self-rule (zero findings), 26 Python tests, format and strict Clippy passed.
- **5A / 3A** · Added bidirectional calculation and same-file literal storage links, with two source buttons, standalone endpoints and explicit limitations. Open examples/basket and trace total. Group by component collapses external neighbors using the existing directory and manifest heuristic and retains individual evidence and missing counts. All 20 Atlas unit tests passed, including ambiguous package names, dynamic key rejection and Python/TS transfers. Refactored statement collection and storage joining after a complexity warning and reran self-rule with zero findings.
- **3B / 3C / 2C** · Zoom at 160% or choose Drill down to show virtualized children, unique same-file class members, variables and control flow. Back, Forward and saved maps retain drill state. Comparison cards expose keyboard focus and labels. Verified source-to-symbol navigation with unsaved edits and restored selection, TypeScript class → method → trace, tour restoration and the native basket example in both themes. Gallery adds three captures. Full gates passed with 537 Rust tests plus self-rule, 26 Python tests and strict Clippy. Three 10k-file runs measured a median p95 of 25.1 ms. Worst frame was 361 ms.
- **2D / 1E** · Verified light and dark views, scale, density, reduced motion and 163% semantic zoom. Added keyboard labels and focus feedback on map connectors. Fixed confirmed tab discard retaining unsaved text, and used file identity so moving a tab cannot discard the wrong buffer. Headless checks exercise Save, Keep editing, Discard and reopen. Recorded the parity matrix and build measurements. Latest local verification passed 539 Rust tests, separate self-rule with zero findings, 26 Python tests, format, workspace build and strict Clippy. Provider tests used stubs. The roadmap is closed on the feature branch.
