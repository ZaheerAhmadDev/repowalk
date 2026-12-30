# UNDERSTAND-VERIFY • active

Work on `roadmap/understand-verify` in hassanraza-ai/repowalk, starting at 487ebd1. Fetch and fast-forward before resuming. [Original proposal](PLAN.md) stays unchanged. Section 19 sets the delivery order. Sections 1–18 and 21 define the detailed workflows and evaluation. Continue across phases, record evidence and push each checkpoint. Keep the fork and upstream separate.

## Delivery ledger

- [ ] 0. Ship Deep Read builds, verify framework migration, build repeatable real project checks, audit overlap, record study and governance needs.
- [ ] 1. Six destinations, depth, onboarding, shared inspector, search, selection and history continuity.
- [ ] 2. Local and revision review, dependencies, effects, impact, test evidence, prompt checklist, visual comparison and export.
- [ ] 3. Feature inference with correction, framework boundaries, sequences, branching, playback and observed evidence.
- [ ] 4. Value and control slices, object state, data lineage, schemas, types and optional trusted language servers.
- [ ] 5. Project memory, history, editor, read-only MCP, PR and CI review, shared investigations and model context.

## Resume

Start with the release workflow, tests and fixed-source probes. Reuse existing Deep Read, Atlas and Changes analysis. Preserve unsupported and unknown cases. Verify with cargo fmt --all --check, cargo test --workspace --locked and cargo clippy --workspace --all-targets --locked -- -D warnings. Use CARGO_PROFILE_DEV_DEBUG=0 in constrained environments. Validate real UI and integrations where available. Human trials require participants and governance needs both owners. Neither is an automated result. Paid services depend on the research described in section 20.

## Log

- Planning checkpoint. 21 numbered sections, six phases and balanced code fences checked. No application changes in this commit.
- Phase 0. Prepare desktop-v2.1.0-preview.5 from 487ebd1 with Deep Read and the egui 0.38 fixes. Prior integration ran 576 tests successfully, 5 ignored, strict Clippy and fmt green. Version metadata validated. Check the draft and platform jobs on the fork, verify bundles and checksums before publication. Continue development separately from the tagged source.
- Phase 0 checkpoint. Desktop packages run 52763064187, draft 503994944, tag at 85c1595. See [FIELD](FIELD.md) for pinned checks, duplication audit, participant protocol and governance questions. The Rust example passed against 487ebd1 and Flask 3.1.2. Initial debug parse plus query times 36.7 ms and 7.9 ms. Other repositories, large-scale timings and human trials remain open. Start the six-destination shell while builds run.
- Phase 1 checkpoint. Six primary labels share existing page and document state. Code is promoted from Explore, Review and Notebook retain the original serialized keys. Depth persists per project with a compact settings fallback. Understand offers guided starting questions and condition hints, Inspect exposes revision and range details. The GUI suite passed 229 tests, two opt-in profiles ignored, including switching depth without losing selection. More work remains on shared search, inspector and presentation across lenses. Next implement the review checklist in core, GUI and CLI.
- Phase 2 checkpoint. Shared local checklist behind Review and CLI review, plus CLI impact. [Usage and limits](REVIEW.md). The locked workspace suite passed 578 tests with five ignored. A disposable checkout identified shipping, an unmatched email requirement, an unrelated layout file and a save operation moved outside its guard. Adjusted wording for definitions losing callers and absent locations after this run. Remaining work includes package manifest changes, stronger prompt matching and associating recorded test hits with changed lines. Continue through feature journeys and tracing, then revisit the ledger.
- Phase 3 checkpoint. [Feature Explorer](FEATURES.md) uses existing local scanning and journey evidence. Supports persistent per-project path grouping, source links, previous/next evidence, explicit gaps, CLI feature lookup. 579 workspace tests passed, 5 ignored. Disposable checkout matched basket.js and routes.js against /api/v2/checkout. Dynamic and framework-generated routes, richer grouping and runtime comparison remain open. Linux build succeeded, Actions artifact download returned HTTP 403. Verify release assets via the draft when attached. Continue with local slicing.
- Phase 2 follow-up · UV-DEPENDENCIES · in_progress · Codex Cloud. Comparing dependency declarations in Review. The phase 4 slicing work remains separate.
- UV-DEPENDENCIES checkpoint · Added direct package.json comparisons to Review, checklist and exports. Added scope, malformed input and staged versus working-tree regressions. Awaiting workspace CI. See [Review](REVIEW.md).
- UV-PREVIEW5-CHECK · in_progress · Codex Cloud. Check phase 0 Preview 5 attachments, source and checksum records. Keep the release in draft.
- UV-DEPENDENCIES · done · Direct package.json declarations in the desktop and CLI, including scope changes and uncertain input. [CI at b3e8a67](https://github.com/hassanraza-ai/repowalk/actions/runs/52773051097) passed formatting, strict Clippy, build and 581 workspace tests, 5 ignored. Other manifest formats remain outside this checkpoint.
- UV-PREVIEW5-CHECK · done · [Verified the draft attachments](PREVIEW5.md) from all three platforms. Release remains unpublished. The separate [baseline audit](https://github.com/hassanraza-ai/repowalk/actions/runs/52764226863) reports advisories for zbus and zvariant. Resolve before release.
- UV-LOCAL-SLICES · in_progress · Codex Cloud. Phase 4 local slicing in Code → Values. No other slicing checkpoint or separate claim found on the shared branch.
- UV-LOCAL-SLICES checkpoint · Added [local input and use slices](SLICES.md) with guards, reversible source filtering and explicit analysis limits. Workspace checks pending. Cross-function slicing and comparison remain open.
- UV-TRACE-VALUE · in_progress · Codex Cloud. Section 13 CLI integration for phase 4 local slices. Add trace-value with precise identifier and path validation.
- UV-LOCAL-SLICES · done · [CI at 4bce048](https://github.com/hassanraza-ai/repowalk/actions/runs/52773953893) passed formatting, strict Clippy, build and 585 workspace tests, 5 ignored. Core tests cover shadowing, limits and unrelated consumers. A headless reader test checks that navigation restores the previous folds. Interactive checks remain separate.
- UV-TRACE-VALUE checkpoint · [CLI and JSON](SLICES.md#trace-a-value-from-the-terminal) use the same local slice as Code. Added an end-to-end command test with repeated identifiers and a Unicode character. CI pending.
- UV-AUDIT · in_progress · Codex Cloud. Phase 0 dependency audit. Patch the roadmap lockfile for zbus and zvariant and verify the resulting resolution. Existing Preview 5 archives remain unchanged.
- UV-AUDIT checkpoint · Updated zbus and zbus_macros to 5.19.2, zvariant to 5.15.2 and zvariant_utils to 4.2.1. Versions and checksums from crates.io-index. No audit exemptions added. Awaiting the combined locked build, tests, Clippy and audit.
- UV-NOTEBOOK-CHECK · in_progress · Codex Cloud. Phase 5 Notebook. Compare saved stops with disk on request and summarize only explicit reading statuses. Keep the original saved anchors intact.
- UV-TRACE-VALUE · done · [Combined CI at 489b9fd](https://github.com/hassanraza-ai/repowalk/actions/runs/52774599470) passed fmt, strict Clippy, build and 586 tests, 5 ignored. The real CLI test confirmed syntax-only selection, Unicode columns, JSON locations and invalid input handling.
- UV-AUDIT · done · [Rust Audit](https://github.com/hassanraza-ai/repowalk/actions/runs/52774599440) passed under the existing policy. Rebuild from a patched commit before distribution. See [Preview 5](PREVIEW5.md). Separate Markdown checks report the existing README div and img tags.
- UV-NOTEBOOK-CHECK checkpoint · [Notebook disk check](MEMORY.md) for saved reading stops. Counts come from explicit choices. The transient scan compares versions off the UI thread and excludes unsaved edits. Workspace verification pending.
- UV-ROUTES · in_progress · Codex Cloud. Phase 3 literal routes in Django urlpatterns and Go http.HandleFunc. Keep generated paths, host routing and ambiguous callbacks out of confirmed results.
