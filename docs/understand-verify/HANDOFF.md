# UNDERSTAND-VERIFY • source delivery and external acceptance

Work on `roadmap/understand-verify` in hassanraza-ai/repowalk, starting at 487ebd1. Fetch and fast-forward before resuming. [Original proposal](PLAN.md) stays unchanged. Section 19 sets the delivery order. Sections 1–18 and 21 define the detailed workflows and evaluation. Continue across phases, record evidence and push each checkpoint. Keep the fork and upstream separate.

## Delivery ledger

The [requirement map](STATUS.md) covers all 47 section 19 items in proposal order. **44 have source, test or release evidence. Three need people outside this checkout.** This fraction counts rows equally. It measures coverage of the plan. It makes no claim about hours, user satisfaction, complete language support or production latency.

| Phase | Evidence | What the checks cover |
| --- | ---: | --- |
| 0 | 5 / 8 | Deep Read release, framework migration, repeatable project checks, packaging and overlap audit |
| 1 | 8 / 8 | Shell, depth, onboarding, shared selection, inspector, history and search |
| 2 | 7 / 7 | Review, dependency and effect changes, impact, prompt, comparison and reports |
| 3 | 8 / 8 | Features, local paths, sequence, playback, observed events and failures |
| 4 | 8 / 8 | Source, values, state, lifecycle, lineage, schema, types and trusted providers |
| 5 | 8 / 8 | Notebook, history, editor, MCP, PR and CI, sharing and model scope |

### External acceptance

1. Run the [private study](study/README.md) with five consenting participants per group. Measure independent task completion, continuity and incorrect jumps against the recorded fixture. Include screen-reader users and native Windows and macOS input. Preserve the limits of the existing automation.
2. Use those observations to identify and rank the most confusing interactions. Keep raw notes private. The blank template and synthetic tests provide no participant outcomes.
3. Record both maintainers' agreement on [ownership and direction](FIELD.md) before representing the fork as a joint release. No approval, governance decision or commercial commitment has been inferred.

## Checkpoint index

Each UV task has its own [board record](../../board/tasks). See the board for active field measurements and follow-ups.

| Phase | Verified checkpoints | Remaining examples |
| --- | --- | --- |
| 0 | [Published Preview 6](PREVIEW6.md), patched dependency audit, native Linux startup and [field checks](FIELD.md) | Participant research, native input beyond Linux and maintainer agreement |
| 1 | Six destinations, depth, [contextual Ctrl+K](#using-the-command-palette), shared selection inspector and pin comparison | Screen-reader and onboarding trials |
| 2 | [Review and impact](REVIEW.md), compound prompt clauses, npm, Composer and Python requirements, PR impact exports and added-line coverage | Additional manifest and CI formats |
| 3 | [Feature Explorer](FEATURES.md), up to two literal same-file mounts, grouped handlers, route filtering, branch assumptions, HTTP outcomes and two-run count changes | Dynamic registrations, deeper nesting and cross-service links need further adapters |
| 4 | [Local slices](SLICES.md), return uses, lifecycle, lineage, [SQL schema](FEATURES.md#inspect-a-sql-schema) and VS Code language providers | Runtime dispatch and complex aliases remain uncertain |
| 5 | [Project memory](MEMORY.md), Git activity, [editor](../../editors/vscode/README.md), [ten MCP tools](../../integrations/mcp/README.md), PR and CI reports, guided trails and model scope | Further editor hosts and user trials of the verified Linux transfer |

### Using the command palette

Open a project and press **Ctrl+K**. Search for **Go to Notebook**, **Go to Review** or another destination, then press Enter. Type **Focus search** to open the Search panel from any destination. The same action is available with **/** outside text fields. Use the arrow keys to choose a result and Escape to cancel.

Type a symbol name or part of a file path in the same box. Matching commands appear first, followed by up to 20 fuzzy source matches. Use the file and line to distinguish definitions with the same name. Press Enter to open the selected source in Code. The Search panel keeps its own query and regex setting.

Type `here:` in Ctrl+K to list up to 20 symbols in the open file. Type `here: run` to narrow by a case-insensitive substring before applying the limit. Press Enter to open the selected definition. The command uses the indexed names, so unsaved changes may differ.

## Resume

Fetch the shared roadmap branch first. Compare new commits and active board records with the dated evidence below. The log retains historical open items for context. Use the table above and the latest checks when deciding what is still open. [STATUS.md](STATUS.md) is the implementation ledger. Preview 6 ships 5779d34. Keep that tag fixed. Later features require a source build and are not in the public preview. Website source and the container pin are staged on this branch. Publishing Pages and GHCR from main requires integration into main. There has been no main merge in this pass.

Consult the [full field measurements](../../benchmarks/field/results/afff7c96/README.md) and [native input checks](../../benchmarks/clipboard/README.md) before repeating earlier probes. Use only explicit user-authorized model requests. Preserve unknown cases and distinguish observed events from static inference. Verify with cargo fmt --all --check, cargo test --workspace --locked and cargo clippy --workspace --all-targets --locked -- -D warnings. Use CARGO_PROFILE_DEV_DEBUG=0 in constrained environments. Validate real UI and integrations where available. Human trials require participants and governance needs both owners. Neither is an automated result. Paid services depend on the research described in section 20.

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
- UV-DOWNLOAD-CHECK · done · Six draft downloads matched GitHub sizes and digests. All three attached checksums passed. [Archive inspection](PREVIEW5.md#independent-download-check) found the desktop and CLI binaries in each. No execution or publication. The patched rebuild remains open.
- UV-FIELD-ROUTES · in_progress · Codex Cloud. Phase 0. Verify named middleware, anonymous callbacks and decorated handlers against immutable Express and FastAPI sources without executing project code.
- UV-FIELD-ROUTES checkpoint · Added [Express and FastAPI](FIELD.md#check-express-and-fastapi-routes) to the pinned local field probe. Both the two-project and four-project invocations passed. Awaiting combined workspace CI.
- UV-SEQUENCE checkpoint · Added a [possible sequence](FEATURES.md#read-a-possible-sequence) to the existing Feature Explorer. Evidence list and diagram share the same cursor, path candidates, limits and source links. Verification pending.
- UV-SEQUENCE · done · [Combined CI at 7cb2023](https://github.com/hassanraza-ai/repowalk/actions/runs/52781864009) passed formatting, strict Clippy, build and 600 workspace tests, 5 ignored. The local suite matched those totals. A headless check switched views at two widths, selected a gap and an alternative route, advanced to the handler and activated the exact source link. No native visual assessment.
- UV-FIELD-ROUTES · done · Same combined CI. The separate local field run checked RepoWalk, Flask, Express and FastAPI. Four selected route sites matched their expected callback lists and three anonymous or dynamic positions stayed unknown. Full application performance and user studies remain open.
- UV-PACKAGE-ACTIONS · in_progress · Codex Cloud. Phase 0. Resolve the [three actionlint findings](https://github.com/hassanraza-ai/repowalk/runs/163372703220) about the desktop artifact downloader. Leave package and release triggers untouched.
- UV-PACKAGE-ACTIONS checkpoint · Three download steps changed to v7. Both workflow files parsed and matched the prior YAML with only those three action references replaced. Awaiting remote checks.
- UV-JOURNEY-RUN · in_progress · Codex Cloud. Phase 3. Show imported call events separately from the inferred journey and allow navigation to uniquely matching call steps. Require a matching Git revision.
- UV-PACKAGE-ACTIONS · done · [Actionlint at d62b76f](https://github.com/hassanraza-ai/repowalk/runs/163374335976) and [YAML lint](https://github.com/hassanraza-ai/repowalk/runs/163374197882) passed with zero annotations. All three Node 20 findings cleared. Package execution remains a separate release check.
- UV-JOURNEY-RUN checkpoint · Added [recorded call comparison](FEATURES.md#compare-recorded-calls) to possible sequences. Reuses the existing runtime import and the exact indexed edge for each resolved call. Local Atlas tests passed, including repeated events, alternatives, stale revisions and unmatched positions. Workspace verification pending.
- UV-LEDGER · in_progress · Codex Cloud. Trace every section 19 requirement to evidence and remaining work. Keep partial delivery distinct from a completed phase.
- UV-LEDGER · done · Compared [the map](STATUS.md) with the unchanged proposal at d458a70. Six phase headings and all 47 requirements match in order. All 15 local links resolved. No whole phase was closed by this audit.
- UV-JOURNEY-RUN · done · [CI at 3a6f353](https://github.com/hassanraza-ai/repowalk/actions/runs/52782804226) passed formatting, strict Clippy, build and 601 workspace tests, 5 ignored. The local suite matched. The headless comparison preserved duplicate events and refused missing revisions, mismatches and ambiguous calls. The separate Markdown checks still flag the existing README HTML.

- UV-NEGATION, UV-CHOICES and UV-RETURN · [CI at 3798b21](https://github.com/hassanraza-ai/repowalk/actions/runs/52787032833) passed 603 tests, 5 ignored. [Review](REVIEW.md) flags common prohibitions. [Possible sequence](FEATURES.md) cycles among route alternatives. [Values](SLICES.md) traces terminal names. Guard selection and downstream use tracing remain open.
- UV-VSCODE and UV-MCP · [Editor commands](../../editors/vscode/README.md) passed six mock checks. [Snapshot queries](../../integrations/mcp/README.md) passed four Python fixture tests. Both remain in progress pending live client checks.
- UV-IMPACT-EVIDENCE and UV-PR-LOCAL · [CI at 3900688](https://github.com/hassanraza-ai/repowalk/actions/runs/52788243102) passed formatting, strict Clippy, build and 606 workspace tests, 5 ignored. [Offline review](REVIEW.md) includes exact and inferred witness counts, local PR endpoint comparisons and optional reported test totals. Test with actual local PR objects before claiming field validation.
- UV-FIELD-SIX · [Six more source baselines](FIELD.md#six-additional-source-baselines) matched across tags and pinned objects. Twenty anchors verified on extracted fixtures. Full evaluation, desktop packages, human studies and governance remain open. No upstream or main changes.

- UV-INTEGRATION and UV-COMPOSER · [CI at 6a17d36](https://github.com/hassanraza-ai/repowalk/actions/runs/52789538560) passed 608 tests, 5 ignored. The new Linux subprocess test caught an MCP mismatch between enclosing names and IDs. The adapter now verifies the call site and a single containing definition. The test queried a real generated Python index without changing its bytes. The same run checked PR totals at HEAD and Composer scopes, invalid declarations and staged changes.
- UV-VSCODE · Added exact selected-value tracing. Node 24 passed all five mocked command argument checks including a repeated identifier after a non-BMP character. Live host, range explanation and returning to VS Code remain open.

- UV-PALETTE-HERE and UV-DESTINATIONS · [CI at 7174a2b](https://github.com/hassanraza-ai/repowalk/actions/runs/52790018973) passed 609 tests, 5 ignored. All 30 ordered destination changes preserved the file, line and dirty source. Scoped Ctrl+K search distinguished two identically named symbols after switching files and retained the sidebar query and regex setting.

- UV-SHARE and UV-DECISIONS · [CI at 4829ad9](https://github.com/hassanraza-ai/repowalk/actions/runs/52791296922) passed formatting, strict Clippy, build and 612 tests, 5 ignored. [Notebook](MEMORY.md) now shares ordered locations without note contents or reading status. Validation checks disk versions and UTF-8 offsets before appending. Explicit decisions and explanations receive warnings for changed or missing files.
- UV-EDITOR-RETURN · The [extension](../../editors/vscode/README.md) can return to an explicitly chosen copied stop. Three Node fixture tests passed with mock editor and filesystem APIs. Exercise a live extension host and OS clipboard before claiming native interoperability.

- UV-LINE-HISTORY · [CI at 1055c92](https://github.com/hassanraza-ai/repowalk/actions/runs/52791952475) passed 612 tests, 5 ignored. Review can use local Git history for a selected source line when HEAD matches the buffer stamp. Verified nested paths, spaces, a leading dash and stale-version rejection.
- UV-LCOV-REPORT and UV-HTTP · [CI at 3ead218](https://github.com/hassanraza-ai/repowalk/actions/runs/52792737656) passed 613 tests, 5 ignored. [PR reports](REVIEW.md#include-lcov-in-a-pr-report) distinguish hit, zero and unmeasured additions with revision checks. [Route details](FEATURES.md#compare-requests-by-http-method) separate explicit matches, differing methods and unknowns.
- UV-PR-LINKS · [CI at 1806ca7](https://github.com/hassanraza-ai/repowalk/actions/runs/52793120648) passed 614 tests, 5 ignored. Generated revision-specific blob URLs from validated repository names and local Git prefixes. Actual repository identity remains supplied by the user.

- UV-DECISION-STEPS · [CI at dacdefb](https://github.com/hassanraza-ai/repowalk/actions/runs/52793684183) passed 615 tests, 5 ignored. [Journey controls](FEATURES.md#stop-at-a-decision-or-exception) select the next explicit condition or exception in evidence order. The scanner preserves source locations without condition or message text. Handler outcomes and branch assumptions remain open.

- UV-PR-MARKDOWN · [CI at e1fb08a](https://github.com/hassanraza-ai/repowalk/actions/runs/52794054826) passed formatting, strict Clippy, build and 615 tests, 5 ignored. The CLI subprocess check verified exact IDs, reported totals and the absent coverage label. A Git fixture checked the zero-hit line number. All 47 requirement rows remain present. The 20 checked local Markdown section references resolved.

- UV-RETURN-USES completed the reader action on top of d07766f. See SLICES.md for the exact binding limit. Locked workspace tests passed, including the new destination, Back and edited-caller probe. Next work covers patched packaging, mixed prompt clauses and journey alternatives.

- Preview 6 supersedes the unpublished Preview 5 build. The lockfile includes the fixes in 489b9fd. Check desktop-v2.1.0-preview.6 jobs, downloaded assets and native startup before distribution.

- Review now separates simple mixed instructions and gives the specific matching finding per changed file in desktop, Markdown and JSON. See REVIEW.md. All three checklist tests passed with cargo test --locked --workspace checklist. Preview 6 package workflow 52900500282 is running on 5779d34.

- Journey registration selection now scopes the diagram, list and decision controls while retaining the original event indices. The sequence_keeps GUI test passed including keyboard-accessible naming, narrow layout, hidden alternatives and exact source navigation. Next focus is local history summaries.

- History and Today now show frequency, churn, co-change and author concentration offline. Verified 13 change tests (including the real Git subproject fixture) and strict locked workspace Clippy. Preview 6 Rust Audit passed. Continue with the four remaining MCP tools and package checks.

- MCP supports all ten requested names, including bounded reverse impact and explicitly supplied offline exports. Seven Python unit tests and python3 -I -B integrations/smoke.py target/debug/repowalk passed. Linux Preview 6 passed downloaded checksum, CLI version, sample map and native Xvfb Code startup at a.rs line 2. Other platform jobs pending.

- Desktop Import PR and review-pr share one 2 MiB metadata reader and strict SHA validation. Locked workspace run passed 619 tests, including malformed endpoint rejection. Native file picker interaction remains unverified.

- Explain Selected Code uses explain-selection to report guarded local effects without a model. Four node --test editors/vscode/*.test.js checks and the selection_bounds CLI test passed. This command postdates Preview 6.

- SQL view and CLI added. cargo test --workspace --locked schema_ passed, including wide and narrow reference navigation, Back, source links, quotes, comments and composite-key refusal. See FEATURES.md. Windows archive and Linux archive verified against checksums and release digests.

- Optional language providers in VS Code are selected per invocation. All five node --test editors/vscode/*.test.js checks passed with mocked editor services. A live extension host and language servers still need field checks. Parallel agents are active on benchmarks/field and Python dependency review. Fetch before pushing.

- Code → Values shows a lifecycle for one local binding with guards, release hints and reassignment boundaries. cargo test --workspace --locked lifecycle passed. Immediately preceding SQL checkpoint passed strict Clippy and 622 tests. Remaining work includes journey assumptions and desktop release verification.

- Journey assumptions filter local branch lines while preserving event indices. Review now identifies calls moving between try, handler and finally. Focused tests branch_rows, sequence_keeps and follows_early passed. Follow up on deeper interprocedural paths and inspector consistency.

- UV-PIP-REVIEW · done · [Python dependency review](PYTHON-REVIEW.md) at dc39007 distinguishes the staged manifest from disk and rejects ambiguous or unsupported input. All 16 focused tests passed. Local workspace formatting and strict Clippy passed, with 625 tests passing and 5 ignored. The separate field measurements use the same CLI source.

- Ctrl+K → Inspect current selection keeps a source or Atlas context over all six destinations. Pin one selection to compare lines and incoming calls. The pin resets when switching projects. Strict Clippy and inspector_keeps_a_pin_across_all_destinations passed. The selected source is local context, independent of the Git revision picker.

- Published [Preview 6](PREVIEW6.md) from 5779d34 on the fork. Eight packaging jobs and Rust Audit passed. Verified all public assets, the three CLI runs, Mac signatures and Linux desktop startup. Windows and macOS desktop interaction remains unverified. Branch README, site and container build pin updated. Pages and GHCR deployment depend on main. Existing public container examples stay on Preview 4 until a new image is published. Locked workspace run through edb78bd passed 629 tests, 5 ignored.

- Added a selection-only model draft between location metadata and source with related lines. The draft_defaults test confirms that this excludes the surrounding call even on the same line. No model requests made.

- Journey playback now exposes HTTP response and catch sites, expandable call evidence and count changes across same-revision runs. Focused responses_require, recorded and sequence_keeps tests passed. See FEATURES.md for the supported subset.

- Trace indexed value now connects Code to transfer analysis with Previous value history. reader_trace_requires passed repeated-name, wrong-column, stale-line and duplicate-binding checks.

- Feature Explorer has alternate same-file callback grouping and mount line evidence for literal Express and FastAPI prefixes. mount_paths and grouping_is_scoped tests passed.

- Added optional review-pr --impact for JSON and Markdown. impact_markdown and integrations/smoke.py passed, including a two-commit disposable Git project with a test path one inferred hop from a changed module.

- State and receiver analysis added after the 634-test run. Focused state_tracks and sibling_resolution tests passed across Rust, Python and TypeScript. TypeScript implements clauses no longer suppress direct class evidence. Inherited or ambiguous calls remain uncertain. See SLICES.md.

- Review refresh now follows unique path and rename matches, restoring a hunk by unique body when line numbers shift. resume_tracks passed including duplicate rejection. Review and journeys also adapt to the selected depth.

### Local value replacement
The slice now stops at a plain reassignment directly in the function body, in either direction. Guarded or self-referential replacements keep alternative inputs. The focused reader slice suite passes including the alias regression. This is a syntax check and cannot establish runtime object identity.

### Independent providers
The [provider check](REVIEW.md#reproduce-the-provider-checks) passed with coverage.py 7.18.1 and the Python MCP SDK 2.4.1 using a disposable repository and the built CLI. The current Linux UI also opened the Atlas source at line 93 under Xvfb with a selected token, call target and source controls visible.

### Minimum desktop and package recovery
All six destinations were reachable by mouse in a loaded project at the supported minimum of 760×480. The [Linux recovery drill](PREVIEW6.md#recovery-check) rejected a damaged copy before extraction. Both tests used disposable data.

### Live VS Code check
[The host test](../../editors/vscode/README.md#live-typescript-check) passed on Linux using VS Code 1.151.1, Xvfb, a fresh profile and a generated trusted sample. The TypeScript provider jumped from line 4 to line 1. The extension used the local CLI to explain the selected expression on line 2. The first run without trust did not permit provider inspection. The product continues to require trust.

### Editor return
The Linux VS Code host also returned from the report to the exact five-character identifier on line 4 using a controlled Notebook payload. The clipboard input and picker were simulated to avoid touching existing clipboard data. Closed UV-EDITOR-RETURN, UV-VSCODE and UV-MCP with the updated verification evidence.

### Source delivery and verification

Checked through 906b1dd including the script indexing changes from aea3ef3. Formatting and strict workspace Clippy passed. The locked workspace suite passed 644 tests with five opt-in checks ignored by default. Five Node tests, seven MCP tests, seven field runner tests and both real CLI smoke scripts passed. [Pinned definitions](FIELD.md#pinned-definition-check-after-the-script-indexing-fix) matched ten isolated files. Excalidraw took over ten seconds cold in debug.

The separate [hosted field checks](https://github.com/hassanraza-ai/repowalk/actions/runs/52903800257) were queued at handoff. Consult the current job and parallel board records before drawing performance conclusions. External acceptance includes the 15-person study, native Mac and Windows interaction, accessibility, clipboard transfer and agreement between owners. No participant or maintainer outcomes are assumed.

The optional Deep Read debug profile measured 24,000 generated lines, 305 ms to the first frame, 494 ms to the target, 29.1 ms p95 over 100 jumps and 15.6 ms p95 over 100 cross-file peeks. The initial Atlas fixture contained fewer than the required 100 tour stops. Use a disposable copy of the whole crates directory for that profile.
The Atlas rerun passed with 192 indexed files and 100 navigation frames. Debug navigation measured 24.3 ms median, 41.9 ms p95 and 55.1 ms maximum. Neither debug profile measures a packaged desktop on native hardware.

### Whole-project search and cache writes

- UV-SEARCH-RANK moved the pinned RepoWalk definition from rank 25 to 2. FastAPI still ranks 31st without a scope.
- UV-FIND-FILE returned the desired FastAPI definition first with [an explicit file](SEARCH.md#narrow-cli-results-to-one-file).
- UV-SCRIPT-NAMES recovered [React’s useState](SEARCH.md#typed-script-declarations) at rank 4 on the whole pinned tree.
- UV-STREAM-ANALYSIS kept [the synthetic cache bytes](CACHE-WRITE.md) identical and reduced the save probe’s peak RSS from 343,620 to 118,448 KiB.

At 34f7d29 formatting and strict workspace Clippy passed. The locked workspace suite passed 646 tests with five ignored. The original 20-repeat field run still uses the earlier binary.

### Reopened delivery
After 011f037, the shared branch gained streamed cache writes, file-scoped find, measurements and an active warm-cache investigation. UV-FIELD-CI, UV-FIELD-MEASURE, UV-FIELD-RUNNER and UV-WARM-CACHE are separate active efforts. This pass owns changed-line branch evidence, review gaps and reconciliation. Keep open work visible even where section 19 has a corresponding UI.

### Changed branch outcomes
Added per-branch LCOV evidence across Code, Review, CLI JSON and Markdown. A coverage.py run confirmed that the guard on line 2 ran but only one of two outcomes was taken, and that line 3 never ran. The real provider test and the filtered coverage and Git comparison tests passed. The UI uses the existing revision and buffer verification.

### Declaration changes and performance follow-up
Review now pairs declarations and defaults across scoped methods and named arrow functions. Partial comparisons cannot infer removals from an exhausted scan. The baseline field report arrived after the previous checkpoint. Full-project results, the scale probe and the independent search corrections are linked from STATUS.md. The warm-cache change landed at 2be1683. This pass will optimize the remaining reference collection cost separately from artifact loading in crates/core/src/refs.rs.

### In-memory references
Replaced two repository-wide owned ID maps per symbol query with borrowed lookups and a position set for attached name-only calls. Ten focused tests passed, including repeated declarations, raw-name collisions and duplicate preservation. [Side-by-side probe](../../benchmarks/refs/README.md) compares the same 250,000 sites with 8872bc8. It isolates collection costs. Re-run the complete field suite before making end-to-end speed claims. Next scope is the Health review queue and GUI probes.

### Test priorities
Health now combines complexity and length distributions, exact incoming test links, source jumps and an optional offline Git history filter. [Usage and evidence limits](REVIEW.md#test-priorities). Both targeted GUI tests passed. The follow-up is path and method evidence from test requests in discovery and Feature Explorer.

### Feature test evidence
Test requests stay out of inferred application journeys. Desktop Feature Explorer filters test gaps and the CLI lists the same method mismatches. Eight discovery tests passed, including same-path GET and POST, unresolved methods, Python and TypeScript clients and exclusion of dynamic and query-bearing paths. Next check is source sharing from the selection inspector.

### Share source locations
Selection inspector links verify the on-disk source and active buffer against the indexed revision. The desktop and CLI share GitHub path encoding. Notebook exports include the Git subdirectory. Strict workspace Clippy passed. Full Git and shell regressions are in the workspace suite.

### Manifest review
Added Cargo and Python project TOML support with private specification comparisons. Eight package tests passed. The final manifest uses only the parser and serde features of the existing locked TOML crate. The preceding full workspace passed 656 tests with five opt-in checks ignored. Next scope covers fuzzy search allocations and repeated GUI symbol scans in search.rs.

### Warm and minified input checks

- UV-WARM-CACHE verified that a clean re-learn skips writing the analysis while stale module data and orphaned variables get repaired on disk.
- UV-SCRIPT-PREVIEWS preserved 8,000 references on one generated line and reduced retained preview bytes from 160,000,000 to 16,429,546. See the [probe and limitations](CACHE-WRITE.md#repeated-references-on-a-minified-line).

On fa50224 formatting, strict workspace Clippy and the locked workspace tests passed locally (653 passed, five ignored). UV-FIELD-MEASURE tracks full-tree verification separately. The original Next.js cold learn was stopped manually after reaching 16,295,008 KiB RSS on a 16 GiB container.

### Script lookup and full-tree search

UV-SCRIPT-LOOKUPS passed strict core Clippy, formatting and the core suite (326 passed, three ignored). On four generated TypeScript input sizes, [the new lookup](CACHE-WRITE.md#matching-declarations-and-uses-in-scripts) produced identical analysis bytes. One 20,000-binding run used 0.550 user CPU seconds after the change compared with 11.961 before.

A [separate search check](SEARCH.md#whole-project-lookup-check) found eight of the ten full-tree targets in the top 20 and all ten first with an explicit file. Next.js returned the expected handler seventh. UV-FIELD-MEASURE continues to track the independent learn and repeated search runs.

### Linux measurement handoff

UV-FIELD-MEASURE recorded both [Linux runs](FIELD-RESULTS.md) with all failures intact. The 20-repeat baseline and 4 GiB recheck exited nonzero. The hosted 10 GiB Next.js check succeeded. UV-SEARCH-DIVERSITY and UV-SCRIPT-MEMORY own the outstanding search and memory investigations.

### Unsaved changes on exit

UV-WINDOW-CLOSE intercepts root window close requests when edits are pending. Keep editing or Escape retains all buffers, including any pending tab confirmation. Discard edits and quit explicitly requests exit. Three headless eframe probes covered clean exit, repeated requests with two dirty files, both cancellation paths, confirmed exit and a pending tab close. A later [Linux window-manager check](https://github.com/hassanraza-ai/repowalk/actions/runs/52922797153) verified cancellation and discard with an edited file. Strict workspace Clippy and formatting passed, as did 668 tests with five ignored.

### Rejected coverage records

UV-COVERAGE-COUNTS fixed missing branch counts in review and the desktop label. The local CLI fixture reproduced a false zero and now reports one excluded branch in JSON and Markdown. Three coverage tests, the real CLI smoke test, formatting, strict Clippy and the workspace suite passed (669 passed, 5 ignored).

### Study preparation

UV-STUDY-KIT supplies [moderator instructions and offline summaries](study/README.md). UV-STUDY-PAIRS checks anonymous matches, group counts, revision identity and per-person timing. Seven synthetic tests passed. The blank template reports no measured outcomes. Study participation and observations are still outstanding.

### Reconciled field and desktop results

- [Full-project verification](../../benchmarks/field/results/afff7c96/README.md) found all ten original unqualified definitions in the top 20 and resolved all 20 scale anchors. The same-host search comparison preserved ordered results. The earlier low-memory failures remain recorded under their original limits.
- [Native transfer and desktop checks](../../benchmarks/clipboard/README.md) passed on three operating systems. Windows and macOS used injected egui input. Linux used X11 keyboard events and AT-SPI queries. All six keyboard destinations reported the correct active state at 760×480 after the palette naming fix. [Workspace CI](https://github.com/hassanraza-ai/repowalk/actions/runs/52923952313) passed 671 tests with five ignored.
- [Composite SQL references](FEATURES.md#inspect-a-sql-schema) now preserve ordered pairs and require complete target columns for navigation.
- The [47-row ledger](STATUS.md) separates source coverage from acceptance. The study requires consenting developers and private observations. The two maintainers must agree on direction. Automated checks cannot establish either outcome.

### Search reconciliation

Preserved UV-SEARCH-BATCH bounded selection and UV-SEARCH-DIVERSITY's best exact match per directory. CLI, palette and sidebar use the declaration from the ranker, including same-line duplicates. Sidebar labels expire on index, metrics, sort, query or regex changes. The [comparison](../../benchmarks/search/README.md) matched ordered results and scores for nine queries on 250,000 symbols. The accented query was slower in this sample. See UV-SEARCH-TOPK for the independent full-sort regression test.

### Linux memory and declaration ranking

- UV-SCRIPT-MEMORY verified [revision 9](CACHE-WRITE.md#revision-9-and-warm-reloads) on the minified fixture and all ten pinned projects. Next.js completed cold and warm under the previous 4 GiB failure limit.
- UV-SEARCH-DIVERSITY verified [directory ranking](SEARCH.md#directory-ranking). All 30 unscoped lookups passed. The [raw observations](field-revision9.json) agree with hosted ranks and index counts.

### CLI examples and snapshot identity

The section 13 examples work from the project directory. [Explain](../../REFERENCE.md#cli) accepts body lines and names tied declarations. [Serve](../../integrations/mcp/README.md) starts the existing read-only MCP server without a separate script install. Python 3.10+ remains a prerequisite. A real fixture exposed a relative-root cache mismatch after using explain. Index construction records an absolute root and rejects stale root metadata on reuse. The smoke test now opens a body line before learning and checks identical standalone and embedded responses, missing-index refusal and unchanged index bytes. The Python SDK initialized the CLI launcher, listed ten tools and retrieved the fixture definition.

Workspace verification passed 674 tests with five opt-in profiles omitted. Both root-binding and generic cache round-trip regressions passed. Formatting, strict Clippy, local CLI smoke, live Python MCP client, coverage.py, five VS Code checks and 24 Python tests passed.

### Pinned line checks and search labels

Ten [single-file body-line checks](../../benchmarks/locations/README.md) matched their exact declaration name, file and starting line. The six field source questions also retained all 20 original anchors. The MCP smoke check now sends a real review export through the bundled adapter and checks the returned commits, path and status without source text. Regex results retain the matched declaration like fuzzy results, including two names sharing one file and line. UV-SEARCH-TOPK's independent cross-batch and Unicode score tests passed on the combined source.

### Search result equivalence

UV-SEARCH-TOPK added two independent regressions and [compared ordered results](SEARCH.md#bounded-search-verification) across three search implementations. All five queries matched. The broad query still exceeded 100 ms at p95 on the shared Linux host. At 7983b28 with the new tests, 674 workspace tests passed and five were ignored. Formatting, strict Clippy and CLI smoke passed.

### Independent Linux acceptance

[Full recheck](RECHECK.md) at 7983b28. All ten cold and 30 warm learns completed with the 4 GiB virtual limit. Thirty unscoped queries agreed with the hosted ranks. The [audit](verify_acceptance.py) verified the original 47 rows and both independent Linux reports. It rejected deliberately changed pins, ranks, medians and an omitted project. Next.js reached 2,549.8 MiB peak RSS for learn. The separate MCP snapshot size cap still applies. UV-FIELD-REPEAT is an additional 20-repeat measurement on an earlier build.

### Self-analysis and generated files

The opt-in self-rule run initially reported a circular dependency between app and sidebar search, plus a warning for a 5,074-line generated lockfile. Palette, keyboard and sidebar now depend on the same rendering-independent search rows. The [length rule](../howto-guardrails.md) can exempt explicit repository-relative paths. RepoWalk exempts only the root Cargo.lock from that warning. Complexity, cycles and import rules still apply. A test checks that an excluded file can still trigger a complexity finding. The self-rule rerun checked 739 files and found zero violations. The combined desktop probe checked exact opens, jumps and previews on 10,000 and 100,000 generated lines. Under shared load, debug p95 jump times were 39.9 and 80.1 ms. Native release budgets require separate measurement.

### Rust incremental analysis

An opt-in probe on a disposable crates copy found an unrelated edit refreshed 192 of 192 analyzable files when trait edges existed. Rust now checks the implementation's type and line against cached inheritance records. If a stale or deleted implementation can leave an edge on a still-cached type, the conservative full Rust refresh stays in place. An unrelated edit can reuse those edges. One fixture reanalyzed zero files after adding Markdown, one after editing a separate function and matched a cold analysis after deleting the impl. All 28 learn tests passed. A later copy reanalyzed 40 of 194 files after the same style of edit to graph/render.rs. The two copies differ, so compare work counts cautiously. Type declarations can still invalidate later files in path order.

The merged source includes UV-NESTED-ROUTES at 4213d4b and its formatting fix, UV-DESKTOP-SCALE's probe at 603ceec and UV-SEARCH-TOPK's independent checks at 212a03e. Workspace tests passed 680 with six opt-in tests skipped by default. Formatting, strict Clippy, the explicit self-rule, CLI smoke, the Python SDK, coverage.py and all ten body locations passed.

### Moderator dry run

The [fixture generator](../../benchmarks/study/README.md) creates two disposable Git projects, each with two committed revisions and two real Python profile traces. It checks boundary behavior, indexed call locations and review results. Two independent generations produced byte-identical keys and traces on Linux. No participant data or outcomes were generated. A 1M-line desktop probe exposed high debug frame latency. This lane owns file-tree rendering only, leaving the scale harness to UV-DESKTOP-SCALE.

### Search benchmark toolchain compatibility

UV-SEARCH-RUNNER reproduced E0463 on Rust 1.101.0 and [fixed dependency discovery](SEARCH.md#reproducing-the-paired-comparison). The unchanged comparison fixture passed all nine queries against 9dc4298.

### Large file lists and changing toolbar height

The Code file tree reuses the directory tree for each index. Expanded folders reserve space for offscreen rows and render the visible range with one row of padding. The last file in a 250-row mouse-scroll test opened after making the name itself a click target. The other tests cover index replacement, releasing the old index and visible ranges.

At c09702c the toolbar change exposed a 54-point vertical offset when switching directly from Code to Focus in Graph. Graph now measures the toolbar before centering. The existing Force and Layered test passed with the original one-point tolerance. The narrow Code → Explore test passed too. UV-CODE-CHROME fixed the indexed shell probe at 0faae70 to follow Code → Explore → Graph. [Workspace CI](https://github.com/hassanraza-ai/repowalk/actions/runs/52943842726) passed. See the [four-size navigation measurements](RECHECK.md#desktop-navigation-at-four-sizes) for remaining latency misses.

### Twenty-repeat field verification

UV-FIELD-REPEAT completed [ten cold learns, 200 warm learns and 200 searches](FIELD-RESULTS.md#twenty-repeats-under-4-gib) at 9dc4298 under the 4 GiB limit. All original ranks and counts matched. The audit verified all three Linux reports and their timing summaries.

### Reopen a project at the last selection

With a saved session, launch RepoWalk without a project argument to reopen the last project. Code restores the active clean selection in the same file. A changed source version uses the existing reading trail warning and approximate line. An explicit `--code path:line` takes priority. The restart position is kept separately from Notebook entries and carries no source text or notes. Dirty files do not persist a restart position. Diagrams resumes the active subtab.

Both [restart probes](../../crates/gui/src/session_resume_probe.rs) first failed on the sample project. The selected call to `step_one` on line 6 became a zero-length selection on line 1, and Modules reopened as Control. Both passed after the fixes. Run `cargo test --locked -p repowalk-gui session_resume_probe -- --nocapture` to exercise the storage round trip, background indexing and first Code or diagram frames.

### Release-profile desktop measurements

UV-DESKTOP-SCALE ran [all four project sizes](DESKTOP-SCALE.md) at 603ceec and 0faae70 plus two additional five-million-line checks. The ten runs verified 50 file opens, 1,000 jumps and 1,000 definition previews. At 0faae70, warm p95 jumps and previews met the proposed targets. One run had a slowest open of 206.18 ms. Both cross-file probes passed, with initial target readiness above 100 ms.

### Search timing follow-up

UV-SEARCH-PATHS discarded a previous-path cache after mixed results. [Stateless ASCII checks](SEARCH.md#ascii-prefix-and-path-scoring) preserved the ordered hits. The broad `normalize` query moved from 74.62 to 55.65 ms median and from 213.47 to 131.82 ms p95 on a shared host. The two broad queries still exceeded 100 ms at p95. At 6138050, formatting, strict workspace Clippy, CLI smoke and 686 workspace tests passed. Six tests were opt-in. Both indexed Code profiles were exercised separately on the pinned desktop builds.

### Integrated verification on 31 December

At 68de249 all 77 UV task records were done. [CI at 6138050](https://github.com/hassanraza-ai/repowalk/actions/runs/52944991346) passed on the combined source. The two subsequent commits added measurements and records. The local locked workspace reported 686 tests passed and six opt-in tests excluded from that count. Formatting, strict Clippy and a separate self-rule check passed with zero findings across 745 files. Five editor tests, 24 Python tests, CLI smoke, the language provider checks, ten body-line locations and all nine ordered search comparisons passed.

The [audit](verify_acceptance.py) recomputes the external share and checks phase totals. It rejected a deliberately overstated Phase 0 in a memory-only test. Run it with the three report paths below to verify 260 ranks and the timing summaries. Keep human validation separate from engineering task status. The three items under [external acceptance](#external-acceptance) remain open. The branch has newer source than Preview 6.

```sh
cd docs/understand-verify
python3 -I -B verify_acceptance.py field-revision9.json acceptance-linux.json field-repeat.json
```

The [optimized desktop recheck](RECHECK.md#optimized-desktop-recheck) independently verified 400 jumps and 400 previews. The five-million-line fixture recorded p95 of 4.80 ms and 33.74 ms respectively. Some smaller fixture opens still exceeded 100 ms. Broader search latency, cold opens and native user trials remain important when evaluating release readiness.

### Optional measurement follow-up

After the 77-task checkpoint, [UV-OPTIONAL-PROBES](../../board/tasks/UV-OPTIONAL-PROBES.json) opened a separate audit of the six opt-in tests. The earlier incremental counts above come from the actual learn calls. Ignore the old final parse timer in `measured_learn_budgets`. At 6138050 it analyzed Rust implementation text from `python.rs` as Python with an empty symbol list. The [corrected measurement](OPT-IN.md#corrected-large-file-measurement) verifies the extracted Rust function against its control-flow graph. Use only disposable fixture copies for that test because it clears the local cache and edits a file. The [independent optimized checks](RECHECK.md#optimized-desktop-recheck) cover all three optional desktop profiles. This audit does not add a new section 19 deliverable.

At 4de0baa all [six opt-in checks](OPT-IN.md) had passed separately on their recorded revisions. The default workspace suite still passed 686 tests with six excluded. Formatting and strict Clippy passed. All 78 UV engineering tasks have verification records. The three external acceptance items remain open.
