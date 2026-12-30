# UNDERSTAND-VERIFY • active

Work on `roadmap/understand-verify` in hassanraza-ai/repowalk, starting at 487ebd1. Fetch and fast-forward before resuming. [Original proposal](PLAN.md) stays unchanged. Section 19 sets the delivery order. Sections 1–18 and 21 define the detailed workflows and evaluation. Continue across phases, record evidence and push each checkpoint. Keep the fork and upstream separate.

## Delivery ledger

- [ ] 0. Ship Deep Read builds, verify framework migration, build repeatable real project checks, audit overlap, record study and governance needs.
- [ ] 1. Six destinations, depth, onboarding, shared inspector, search, selection and history continuity.
- [ ] 2. Local and revision review, dependencies, effects, impact, test evidence, prompt checklist, visual comparison and export.
- [ ] 3. Feature inference with correction, framework boundaries, sequences, branching, playback and observed evidence.
- [ ] 4. Value and control slices, object state, data lineage, schemas, types and optional trusted language servers.
- [ ] 5. Project memory, history, editor, read-only MCP, PR and CI review, shared investigations and model context.

## Checkpoint index

Each UV task has its own [board record](../../board/tasks). The checkboxes above cover whole phases. A finished task can leave other work in its phase open.

| Phase | Verified checkpoints | Remaining examples |
| --- | --- | --- |
| 0 | [Draft assets](PREVIEW5.md), patched source audit, [field checks](FIELD.md) | Rebuild from patched source, independently test downloads, broaden real-project probes, conduct participant study and agree governance |
| 1 | Six destinations, depth, [Ctrl+K commands, symbols and paths](#using-the-command-palette) and sidebar visibility | Shared inspector actions, contextual search and onboarding across lenses |
| 2 | [Review and impact](REVIEW.md), direct package.json dependencies and [revision-matched line hits](REVIEW.md#compare-added-lines-with-recorded-test-hits) | Broaden manifest coverage, improve prompt matching and carry selected evidence into export |
| 3 | [Feature group corrections and literal journeys](FEATURES.md), Django and Go adapters | Branch choices, visual sequences and recorded-run comparisons |
| 4 | [Local slices](SLICES.md), guard context, trace-value CLI, direct member operations, [slice comparison](SLICES.md#compare-two-slices) and [direct argument tracing](SLICES.md#follow-a-value-into-a-function) | Trace return values, inspect lifecycles, schemas, lineage and type evidence |
| 5 | [Notebook status and file changes](MEMORY.md) | Revision summaries, editor integration, read-only MCP, PR and CI workflows and shared investigations |

### Using the command palette

Open a project and press **Ctrl+K**. Search for **Go to Notebook**, **Go to Review** or another destination, then press Enter. Type **Focus search** to open the Search panel from any destination. The same action is available with **/** outside text fields. Use the arrow keys to choose a result and Escape to cancel.

Type a symbol name or part of a file path in the same box. Matching commands appear first, followed by up to 20 fuzzy source matches. Use the file and line to distinguish definitions with the same name. Press Enter to open the selected source in Code. The Search panel keeps its own query and regex setting.

## Resume

Check the latest task records and commits before claiming work. The reader can follow direct arguments one call at a time. Keep unknown dispatch and transformed arguments explicit when broadening the analysis. The external release, participant and governance gates remain open. Reuse existing Deep Read, Atlas and Changes analysis. Preserve unsupported and unknown cases. Verify with cargo fmt --all --check, cargo test --workspace --locked and cargo clippy --workspace --all-targets --locked -- -D warnings. Use CARGO_PROFILE_DEV_DEBUG=0 in constrained environments. Validate real UI and integrations where available. Human trials require participants and governance needs both owners. Neither is an automated result. Paid services depend on the research described in section 20.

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
- UV-NOTEBOOK-CHECK · done · [CI at cf4566d](https://github.com/hassanraza-ai/repowalk/actions/runs/52775328591) passed fmt, strict Clippy, build and 587 tests, 5 ignored. The new disk check regression covers changed, missing, non-UTF-8 and out-of-root files without mutating source. Native interaction has not been evaluated.
- UV-ROUTES checkpoint · [Django and Go literal path candidates](FEATURES.md#framework-examples) feed the existing journey. Added scanner and frontend-to-handler regressions. CI pending.
- UV-PALETTE · in_progress · Codex Cloud. Phase 1 command palette. Fix invisible sidebar actions from Review and Notebook, reuse the six workspace destinations and verify keyboard navigation.
- UV-ROUTES · done · [CI at b5fe120](https://github.com/hassanraza-ai/repowalk/actions/runs/52775734679) passed fmt, strict Clippy, build and 589 tests, 5 ignored. Discovery tests preserve literal paths and drop metadata. The headless journey resolves the named Django view and leaves a qualified view as a gap.
- UV-PALETTE checkpoint · Ctrl+K now offers the same six destinations as the toolbar. Sidebar commands return to Explore and reveal the chosen panel even from an expanded Atlas. Search and Focus search share one row. A keyboard probe covers Notebook → Search. CI pending.
- UV-PALETTE · done · [CI at 1067692](https://github.com/hassanraza-ai/repowalk/actions/runs/52776290972) passed formatting, strict Clippy, build and 590 tests, 5 ignored. The headless shell typed both commands, opened Notebook and verified that Search became visible with keyboard focus. No on-screen evaluation was performed.
- UV-REVIEW-HITS · in_progress · Codex Cloud. Phase 2 Review. Join target-side changed lines to revision-matched LCOV records. No test execution or network access.
- UV-REVIEW-HITS checkpoint · Desktop [Review](REVIEW.md#compare-added-lines-with-recorded-test-hits) compares LCOV with added lines across the selected file. Stage, disk and mismatched revisions are excluded. Added target-line parsing and evidence-gating tests. Workspace checks pending.
- UV-STATE · in_progress · Codex Cloud. Phase 4 state inspection. Distinguish changes to an object's stored fields from use of a key, value or method receiver.
- UV-REVIEW-HITS · done · [CI at 6a10545](https://github.com/hassanraza-ai/repowalk/actions/runs/52777041950) passed formatting, strict Clippy, build and 592 tests, 5 ignored. Verified multi-hunk target numbering, context exclusion, positive versus zero and absent records, and rejection of other targets. Desktop LCOV controls were compiled, not manually exercised.
- UV-STATE checkpoint · [Local state inspection](SLICES.md#inspect-local-state) in Values distinguishes direct writes, compound updates, method calls and property reads. Earlier member writes participate in input slices. Rust, Python and TypeScript regression fixtures added. CI pending.
- UV-STATE · done · [CI at 62ae656](https://github.com/hassanraza-ai/repowalk/actions/runs/52777505251) passed fmt, strict Clippy, build and 593 workspace tests, 5 ignored. Tested nested receiver writes, separate index keys, compound updates and unknown method effects in Rust, Python and TypeScript. These are syntax roles, not runtime observations.
- UV-COMPARE-SLICES · in_progress · Codex Cloud. Compare two local slices without carrying evidence across file or revision changes.
- UV-COMPARE-SLICES checkpoint · [Compare two slices](SLICES.md#compare-two-slices) in Values, jump to matching lines and return to the exact first selection. Added reader and headless shell regressions. Verification pending.
- UV-ARGUMENT-TRACE · in_progress · Codex Cloud. Follow a selected argument through one explicit call boundary to its parameter uses. Reuse existing source navigation.
- UV-COMPARE-SLICES · done · [CI at 16e9988](https://github.com/hassanraza-ai/repowalk/actions/runs/52778799896) passed formatting, strict Clippy, build and 595 workspace tests, 5 ignored. The headless shell selected A and B, compared their shared and distinct lines, returned to A and cleared it. A second test checked file and revision invalidation.
- UV-ARGUMENT-TRACE checkpoint · Values offers [Trace parameter uses](SLICES.md#follow-a-value-into-a-function) for direct identifiers. Checks full target name and source version, keeps method dispatch uncertainty and uses shared Back navigation. Added headless cross-file and stale-target regressions. Verification pending.
- UV-UNIFIED-SEARCH · in_progress · Codex Cloud. Bring indexed symbol and file results to Ctrl+K alongside existing commands. Keep sidebar queries independent.
- UV-ARGUMENT-TRACE · done · [CI at 7eea031](https://github.com/hassanraza-ai/repowalk/actions/runs/52779404433) passed formatting, strict Clippy, build and 598 tests, 5 ignored. The headless shell traced total into amount in another file and returned with Back. Unit tests rejected stale versions, name prefixes and rest parameters.
- UV-UNIFIED-SEARCH checkpoint · Ctrl+K now shares ranked symbol and path matches with Search. Added a keyboard test for two definitions with the same name and a file jump. Workspace verification pending.
- UV-SEQUENCE · in_progress · Codex Cloud. Phase 3. Show a possible sequence in Feature Explorer with selectable steps, explicit gaps and source jumps. Preserve the evidence list and avoid assuming a runtime order.
- UV-UNIFIED-SEARCH · done · [CI at aec6204](https://github.com/hassanraza-ai/repowalk/actions/runs/52780320838) passed formatting, strict Clippy, build and 599 workspace tests, 5 ignored. The headless keyboard test selected a duplicate definition by path and line, opened a file and preserved the separate regex query. The same eight palette-related tests passed locally.
- UV-DOWNLOAD-CHECK · in_progress · Codex Cloud. Phase 0. Independently verify Preview 5 archive downloads while the sequence tests build. No changes to the draft.
