# Deep Read · DEEP-READ

Branch `feature/deep-read` on `hassanraza-ai/repowalk`. Baseline 5190f7a. Read [PLAN](PLAN.md) for the original product spec, [concept](concept.html) for the hand-authored interaction reference. Production must use real source. Keep each checkpoint tested, commit this log with it and push to origin. Do not release or merge without instruction.

**Implementation complete on the feature branch.** The tested code is d283a4c. See [validation](VALIDATION.md) for the two release profiles, reference checks and scope of the automated tests. The remaining human study and any live provider evaluation are separate from delivery of the code.

## Delivery checklist

- [x] 1 · Rust receiver and arity regression, revision-aware spans, Unicode and CRLF, navigation round trip with editor and map state.
- [x] 2 · Unified Code view, file tree and outline, virtualized source, scope, selection levels, fold, peek, pin, back, search, edit, existing actions and entry points.
- [x] 3 · Argument mapping and value traces, reads and writes, effects, branch and exit navigation, uncertainty. Check Rust, JS, TS, Python fixtures.
- [x] 4 · What-if assumptions, alternative paths, coverage and ordered recording import, revision checks and comparison.
- [x] 5 · Hunk review, test context, bookmarks and questions, saved trail, resumption and export.
- [x] 6 · Local and opt-in external explanations with source preview, performance measurement, language support matrix, docs, visual and keyboard QA.
- [x] Final · Workspace tests, formatting, lint, real walkthrough, report limitations and external usability study separately.

## Reproduce the current build

- Read [the walkthrough](README.md) and [validation protocol](VALIDATION.md). Use the argument after the repository path, for example `cargo run -p repowalk-gui --locked -- . --code crates/gui/src/atlas/mod.rs:93`.
- Run `cargo test -p repowalk-gui --locked deep_read` for the shell probes, then use the full gates in VALIDATION.md.
- The parser and reader live in `crates/core/src/reader` and `crates/gui/src/text/reader`. The independent Rust use collector is in `crates/core/src/analyze/rust.rs`. Its private incremental receiver cache is in `learn.rs`. Shared history and the per-project journal live in `crates/gui/src/atlas/workspace` and its sibling module.
- Keep provider access explicitly opt-in. Source-only inspection never runs the selected repository. Compare runtime evidence only with the recorded revision.
- Preserve the original study for reference. Its five hand-authored examples illustrate possible behavior. The app computes conditional paths from source and requires separate recordings for observed execution.

## Validation boundaries

- End-to-end usability with five people requires a separate user study. No human results are assumed. CPU timing is measured separately from display latency.
- Analysis is bounded. Direct positional calls and local assignments have the strongest evidence. Dynamic dispatch, aliases through arbitrary containers, macros and callback implementations can remain unresolved. Navigation can always fall back to source.
- The release and GitHub Pages still describe Preview 4. This feature branch is for review. No merge, new packages or deployment are part of this task.

## Design decisions and scope

| Area | Behavior on this branch |
| --- | --- |
| Reading layout | The existing project tree stays available. Outline and selection details share one panel. On smaller screens the panel moves below the source. Inspector uses a double-click to open a source location. Pin holds one passage while the user navigates. |
| Control and data flow | Grow or shrink a real syntax range, inspect guards and follow explicit value transfers one step at a time. What if filters possible effects in source order. It cannot prove feasibility or predict runtime values. |
| Review | Full Git hunks remain available alongside guard comparisons. The comparison considers up to 500 effects per side and skips ambiguous repeat matches. Saved serves as the reading queue. Related tests are leads. Only an appropriate imported run establishes execution evidence. |
| Versions | Touched notes are marked for review and reopen near the old line. There is no automatic remapping to another definition based solely on a spelling match. |
| Model validation | The editable selection prompt is tested locally. No hosted or local model was contacted and no model output quality is claimed. |

## Checkpoints

- Planning only. Copied the approved scope and interactive reference before implementation. The reference includes examples, not computed evidence.
- Core evidence checkpoint. Added source-version anchors, selection ranges, argument pairing with arity checks, direct Rust field receivers, bounded scope effects and guard/binding sites. Invalidated pre-fix cache headers without changing Index schema. The full locked core suite passed including seven new reader tests. Dynamic method owners, unsupported destructuring and aliases remain uncertain. Next integrate the reader and restore anchors in shared history.
- Desktop reader checkpoint. Code replaces the separate Text and Read toolbar buttons. Summary and Edit keep their previous functionality. Added syntax-aware virtual rows, outline, signature and folds, Grow/Shrink, inline Peek, pinned text, Find, argument navigation, local sites, guard highlights, graph jump and shared positional history. Inspector double-click and the GUI argument `--code path:line` open source. Verified 224 GUI tests, 1 ignored. A first native screenshot exposed startup Overview overriding --code. Adjusted startup routing, rerun the direct launch in final QA. Next finish What if and Run, then saved notes, semantic review and provider context. Further work includes keyboard routes, longer round-trip checks and large-file performance.
- Paths and evidence checkpoint. What if supports per-guard assumptions, alternative comparison and stepping through matching effects in source order. Run preserves trace event order, compares consecutive traces, checks recording revisions and verifies the selected buffer against a Git blob before displaying measured lines. This is a structural filter, not an interpreter. 224 core library and 224 GUI tests passed independently. Next add journal ranges and hunk review, then optional explanations and integrated QA.
- Reading and review checkpoint. Saved now stores a per-repository queue of versioned ranges with questions and status, reordering, Markdown copy and stale-range warnings. Changes compares guards around aligned effects, with a hunk navigator and links to indexed working-tree lines. 225 core library and 225 GUI tests passed, including an unchanged write moved outside a condition and stale note restoration. The comparison is bounded and omits duplicate alignments. Next selection-specific provider drafts, keyboard routes, benchmark, lint and end-to-end QA.
- Provider and navigation checkpoint. Reused the editable local/API dialog for source selections. Default draft includes locations/counts with no source snippets. Including source takes a separate action. Added Teach, syntax hints, keyboard controls, a 10-stop Back/Forward probe with dirty text and a CPU benchmark. GUI 227 passed, one ignored. On this debug build a synthetic 24k-line file parsed in 336 ms, warm selection p95 1.29 ms and parameter lookup p95 18.4 microseconds. No model calls sent. Next improve assignment links, large-file outline, review references, QA and documentation.
- Added an interactive proportional file strip with outline filters, fold controls and virtualized definition rows. Values now links inputs and assigned names in both directions. The renamed checkout fixture passed across Rust, Python, JS and TS. The 226-test core library run and strict workspace Clippy passed. Next run full workspace and native regression checks.
- Desktop integration milestone. The shared-history test preserved ten stops and a dirty draft. A new native shell probe followed the real Atlas argument into Map::follow, restored its original byte selection, opened What if and saved a stop. Both probes passed. Added caller metrics, callback checks and background syntax parsing above 128 KiB. Direct --code startup was confirmed in a native capture. The earlier integrated workspace run passed 573 tests with four ignored. Re-run after final UI and export changes.
- Reader polish. Added drag selection, plain-language operation summaries, GitHub commit links for verified stops and balanced detail tabs. The locked workspace suite passed 574 tests with four opt-in checks ignored. Strict Clippy passed. A separate CLI check uncovered an independent Rust resolver in the analysis pass. Next reconcile its method targets and test moved declarations on a warm cache.
- Documentation checkpoint. Added the native desktop screenshot, guide, validation procedure and project development skill. The screenshot is the application running against the two Atlas files. The original line 88 example moved to line 93 in this branch. Use the statement text when comparing revisions.
- CLI reconciliation. Rust Analysis now records method token coordinates and caches receiver and argument evidence outside the frozen Index. Warm learns rebind unchanged callers against current definitions and reject incompatible signatures. Prevented double-counting the method as a field. The core library passed 227 tests including relocation, arity mismatch and the updated callback case. Verify both refs queries with a rebuilt CLI and rerun workspace gates.
- Warm-cache correction. The rebuilt CLI resolved the original call only under `spatial.rs:34` in both the focused example and a copy of RepoWalk’s crates. Repeated queries exposed full Rust reanalysis whenever an unchanged manifest coexisted with trait implementations. Changed the invalidation check to compare file stamps. The regression test verifies reuse and invalidation on a subsequent edit. Both CLI queries now report zero files reanalyzed on the unchanged 164-file checkout. Next record desktop frame timings and final workspace checks.
- Desktop performance checkpoint. Added an opt-in profile that asserts the open line and preview contents, drives 100 jumps and invokes Peek 100 times on a 24,000-line file. Initial unoptimized jump p95 reached 104 ms. Reused the visible row map across navigation, rebuilding it when folds, documents or history require it. After that change all 576 regular tests passed, five opt-in tests were skipped by default, and formatting and strict workspace Clippy passed. Record release-mode timings separately in VALIDATION.md.
- Final verification. Both optimized desktop runs passed with first frames under 41 ms, p95 jumps under 14 ms and p95 previews under 10 ms. These are headless app frames for a generated source file. One debug run remained just above the jump target. Checked local documentation links and board artifacts. No packages, deployments or main branch changes.

## Main integration

The user subsequently requested the merge to the fork’s main branch. The README now features seven native captures from Flask 3.1.2, the original Rust walkthrough and the two optimized frame measurements. The longer documentation lives in [REFERENCE.md](../../REFERENCE.md). Preview 4 binaries predate this work.
