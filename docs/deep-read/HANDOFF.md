# Deep Read · DEEP-READ

Branch `feature/deep-read` on `hassanraza-ai/repowalk`. Baseline 5190f7a. Read [PLAN](PLAN.md) for the original product spec, [concept](concept.html) for the hand-authored interaction reference. Production must use real source. Keep each checkpoint tested, commit this log with it and push to origin. Do not release or merge without instruction.

## Delivery checklist

- [ ] 1 · Rust receiver and arity regression, revision-aware spans, Unicode and CRLF, navigation round trip with editor and map state.
- [ ] 2 · Unified Code view, file tree and outline, virtualized source, scope, selection levels, fold, peek, pin, back, search, edit, existing actions and entry points.
- [ ] 3 · Argument mapping and value traces, reads and writes, effects, branch and exit navigation, uncertainty. Check Rust, JS, TS, Python fixtures.
- [ ] 4 · What-if assumptions, alternative paths, coverage and ordered recording import, revision checks and comparison.
- [ ] 5 · Hunk review, test context, bookmarks and questions, saved trail, resumption and export.
- [ ] 6 · Local and opt-in external explanations with source preview, performance measurement, language support matrix, docs, visual and keyboard QA.
- [ ] Final · Workspace tests, formatting, lint, real walkthrough, report limitations and external usability study separately.

## Resume

Start at crates/core/src/resolve.rs. Reproduce the incorrect exact edge for Atlas::go line 88. Preserve serialized analysis contracts. Run cargo test --locked -p repowalk-core, then cargo test --locked -p repowalk-gui for integration. Keep model access optional and use existing provider boundaries. Never execute a repository being inspected.

## Checkpoints

- Planning only. Copied the approved scope and interactive reference before implementation. The reference includes examples, not computed evidence.
- Core evidence checkpoint. Added source-version anchors, selection ranges, argument pairing with arity checks, direct Rust field receivers, bounded scope effects and guard/binding sites. Invalidated pre-fix cache headers without changing Index schema. The full locked core suite passed including seven new reader tests. Dynamic method owners, unsupported destructuring and aliases remain uncertain. Next integrate the reader and restore anchors in shared history.
- Desktop reader checkpoint. Code replaces the separate Text and Read toolbar buttons. Summary and Edit keep their previous functionality. Added syntax-aware virtual rows, outline, signature and folds, Grow/Shrink, inline Peek, pinned text, Find, argument navigation, local sites, guard highlights, graph jump and shared positional history. Inspector double-click and the GUI argument `--code path:line` open source. Verified 224 GUI tests, 1 ignored. A first native screenshot exposed startup Overview overriding --code. Adjusted startup routing, rerun the direct launch in final QA. Next finish What if and Run, then saved notes, semantic review and provider context. Further work includes keyboard routes, longer round-trip checks and large-file performance.
- Paths and evidence checkpoint. What if supports per-guard assumptions, alternative comparison and stepping through matching effects in source order. Run preserves trace event order, compares consecutive traces, checks recording revisions and verifies the selected buffer against a Git blob before displaying measured lines. This is a structural filter, not an interpreter. 224 core library and 224 GUI tests passed independently. Next add journal ranges and hunk review, then optional explanations and integrated QA.
- Reading and review checkpoint. Saved now stores a per-repository queue of versioned ranges with questions and status, reordering, Markdown copy and stale-range warnings. Changes compares guards around aligned effects, with a hunk navigator and links to indexed working-tree lines. 225 core library and 225 GUI tests passed, including an unchanged write moved outside a condition and stale note restoration. The comparison is bounded and omits duplicate alignments. Next selection-specific provider drafts, keyboard routes, benchmark, lint and end-to-end QA.
- Provider and navigation checkpoint. Reused the editable local/API dialog for source selections. Default draft includes locations/counts with no source snippets. Including source takes a separate action. Added Teach, syntax hints, keyboard controls, a 10-stop Back/Forward probe with dirty text and a CPU benchmark. GUI 227 passed, one ignored. On this debug build a synthetic 24k-line file parsed in 336 ms, warm selection p95 1.29 ms and parameter lookup p95 18.4 microseconds. No model calls sent. Next improve assignment links, large-file outline, review references, QA and documentation.
- Added an interactive proportional file strip with outline filters, fold controls and virtualized definition rows. Values now links inputs and assigned names in both directions. The renamed checkout fixture passed across Rust, Python, JS and TS. The 226-test core library run and strict workspace Clippy passed. Next run full workspace and native regression checks.
