# Roadmap evidence and remaining work

This is a coverage map of [section 19](PLAN.md#19-the-roadmap-i-would-actually-follow) through the [Markdown review checkpoint](https://github.com/hassanraza-ai/repowalk/commit/e1fb08ab0a9803bda55b7c2a6f7e02f333ac3a9b). Each row names what can be checked today or what still needs implementation. The [handoff](HANDOFF.md) links verification runs and the [task board](../../board/tasks) tracks ownership. A completed checkpoint can cover only part of a row.

The next product priorities follow the proposal’s closing recommendation. Improve prompt review, make journey alternatives explicit and trace returned values across calls. Keep the release and study gates visible alongside these changes.

## Phase 0 — Stabilization and real-world validation

See [package checks](PREVIEW6.md) and [field checks](FIELD.md).

| Requirement | Evidence and remaining work |
| --- | --- |
| Publish updated desktop binaries containing Deep Read | Published Preview 6. Verified three packaged CLIs, Linux desktop startup and all six public assets. |
| Resolve outstanding regressions after the framework upgrade | Headless GUI probes pass. Test the native shell, text rendering, input and accessibility after the framework upgrade. |
| Implement repeatable real-project benchmarks | Four projects have analysis checks and six more have pinned source answers. Run all ten through RepoWalk and measure memory, correctness and latency at the proposed sizes. |
| Test main workflows with actual developers | External. Run the consent-based study with five people in each of the three groups. |
| Identify the most confusing interactions | External. Record hesitation, missed evidence and wrong jumps during the study, then rank by observed impact. |
| Establish a reliable release pipeline | All eight Preview 6 jobs passed with the updated downloader. A recovery drill remains. |
| Review existing feature duplication | The overlap audit identified shared buffers, duplicated labels and reusable evidence sources. Revisit after the next navigation changes. |
| Establish agreement with the original author about the project's direction | External. Both maintainers must agree on contribution scope, branding, releases and ownership. |

## Phase 1 — Product consolidation

See the [shell probes](../../crates/gui/src/shell_probe.rs) and [palette guide](HANDOFF.md#using-the-command-palette).

| Requirement | Evidence and remaining work |
| --- | --- |
| Six-destination navigation | Toolbar and palette expose the six destinations. Verify each entry point at small sizes and with assistive technology. |
| Shared selection and navigation state | Probes cover ten reading stops, dirty buffers and branching history. All 30 ordered destination pairs preserved a dirty document and line in the headless probe. Verify native keyboard and focus behavior. |
| Universal inspector | Inspect current selection opens over all six destinations with pin comparison, local explanation, references, source and Atlas jumps. |
| Consistent visual design system | The shell uses shared theme tokens. Audit density, focus and contrast across panels on native displays. |
| Progressive technical depth | Depth changes retain the selected expression. Check novice and advanced detail across Review and feature journeys. |
| Unified search and command palette | Ctrl+K opens commands, files and symbols. `here:` scopes symbol results to the open file. Measure latency on large indexes. |
| Better onboarding | Starting questions and project entry points are available. Measure first successful investigations without coaching. |
| Remove redundant interface elements | Navigation labels are consolidated. Compare overlapping graph, flow and inspector actions before removing controls. |

## Phase 2 — AI change review

See the [desktop and CLI review guide](REVIEW.md).

| Requirement | Evidence and remaining work |
| --- | --- |
| Working-tree and branch comparisons | Working tree, index and Git revisions are selectable. Preserve snapshot identity for every new evidence source. |
| Behavioral change detection | Changed guards and calls are surfaced. Review distinguishes try, handler, normal completion and finally contexts. Regression tests cover early return and throw. |
| Change impact | CLI `impact --evidence` separates exact and inferred counts along a witness. review-pr --impact includes bounded witnesses and confidence counts in Markdown and JSON. |
| New dependency identification | Review compares npm, Composer and [simple Python requirements](PYTHON-REVIEW.md). Unsupported Python declarations produce an unknown result. Further manifest formats remain open. |
| Review against an original prompt | Desktop and CLI flag possible English prohibitions, including unmatched lines. Mixed clauses link the first matching finding or label path-only evidence. Conflicts still require review. |
| Visual before-and-after comparisons | Before and after source and project maps are available. Test preservation of selected evidence across changed and moved code. |
| Exportable review reports | PR Markdown and JSON include per-file added-line counts, up to 100 zero-hit locations, source links and evidence limits. Verify on representative provider reports. |

## Phase 3 — Feature and execution understanding

See [Feature Explorer](FEATURES.md) and the [local path evaluator](../../crates/core/src/reader/paths.rs).

| Requirement | Evidence and remaining work |
| --- | --- |
| Framework-aware route discovery | Literal registrations include Django and Go. Same-file Express and FastAPI literal mounts add labeled candidate paths. Dynamic registrations remain uncertain. |
| Feature Explorer | Local group corrections persist. By handler groups paths using same-file callback evidence. |
| Frontend-to-backend connections | Routes distinguish same, different and unknown explicit request methods. Service and deployment boundaries remain uncertain. |
| Interactive sequence diagrams | The selectable diagram shares source links and a cursor with the evidence list. Call details exposes endpoints, confidence and the indexed target link. |
| Conditional path exploration | Both views isolate one selected registration with its own decisions and exceptions. Assume true or false filters one decision locally and keeps ambiguous lines. |
| Execution playback | Step controls jump to explicit decisions or exceptions in evidence order. Includes literal HTTP success and error response navigation. |
| Recorded execution integration | Imported events can select unique steps at a matching revision. Two matching revisions show changed counts alongside separate event order. |
| Failure-path discovery | Explicit raises and throws appear separately from gaps. Catch boundaries and literal HTTP errors are separate leads. Delivery and actual handling remain unknown. |

## Phase 4 — Advanced source and data intelligence

See [slices and state](SLICES.md) and [existing transfer analysis](../../crates/gui/src/atlas/lineage.rs).

| Requirement | Evidence and remaining work |
| --- | --- |
| Program slicing | Local inputs, uses, guards, two-slice comparison and CLI are available. Extend precision for aliases and control dependencies. |
| Cross-function value tracing | Values can follow a direct argument or inspect the inputs of a simple returned name. Trace uses in caller follows a simple return to subsequent uses of its exact binding and rejects changed buffers. |
| State transitions | Direct field writes and updates appear in source order. Show transitions and their conditions across methods. |
| Object lifecycle inspection | Values links local construction, mutation, passing, return and possible disposal with guards. Aliases and cross-method ownership remain uncertain. |
| Data lineage | Trace indexed value links exact saved uses to assignment, argument, return and storage evidence. Previous value retains up to 100 hops. |
| Database structure visualization | Open SQL schema and CLI schema inspect one DDL file. Foreign key navigation includes Back, source lines and unresolved targets. Composite keys and migrations remain unsupported. |
| Enhanced type resolution | Receiver checks and local definitions support some jumps. Verify overloads, unions and interface implementations against fixtures. |
| Optional language-server integration | VS Code offers per-invocation installed providers for definitions, types, references, implementations and overloads in trusted projects. Parser tools remain independent. Live server validation remains. |

## Phase 5 — Project intelligence and integrations

See [Notebook](MEMORY.md), [local history](../../crates/gui/src/atlas/review.rs) and [model controls](../../crates/gui/src/atlas/assistant.rs).

| Requirement | Evidence and remaining work |
| --- | --- |
| Project Memory | Notebook flags explicit decisions and explanations on changed or missing files. Verify stale evidence handling with users. |
| Git history intelligence | Review follows the selected Code line at a matching HEAD buffer. History and Today rank frequent paths by touches and churn and show co-changes and author concentration. |
| VS Code extension | [Local extension](../../editors/vscode/README.md) opens indexed lines, traces selected identifiers and shows local reports. Copied Notebook stops can reopen a selected range. Explain Selected Code supports multiline ranges. Verify in a live host. |
| Read-only MCP server | [Snapshot server](../../integrations/mcp/README.md) serves all ten tools. A local stdio test uses an actual index and value export. Feature lookup uses paths and names. Check third-party clients. |
| GitHub pull request import | CLI `review-pr` reads endpoint metadata offline and exports exact blob links. Desktop Import PR accepts a local GitHub event or PR file through the same parser. |
| CI reports | Desktop reads selected LCOV records. CLI `review-pr` accepts revision-matched test totals and LCOV. Verify provider-specific formats. |
| Shareable guided investigations | Notebook exchanges ordered, note-free anchors. Checks include version, indexed path and UTF-8 boundaries. Verify cross-platform clipboard behavior. |
| Improved optional model integration | Model controls include prompt review and citation checks. Ask about selection distinguishes locations, selected source only and related evidence. Offline workflows remain independent. |
