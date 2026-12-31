# Roadmap evidence and remaining work

This ledger follows the 47 requirements in [section 19](PLAN.md#19-the-roadmap-i-would-actually-follow). Each row describes the source branch unless it explicitly refers to a release. [Preview 6](PREVIEW6.md) ships 5779d34. See the [handoff](HANDOFF.md) for the chronological verification record and [board](../../board/tasks) for parallel work.

**44 of 47 rows (93.6%) have implementation, release or verification evidence. 6.4% remain by item count.** The three rows labeled External depend on the developer study, ranking its observations and agreement between maintainers. See [external acceptance](HANDOFF.md#external-acceptance) for the conditions. Run `python3 -I -B docs/understand-verify/verify_acceptance.py docs/understand-verify/field-revision9.json` to recompute the share, compare the handoff totals and check plan alignment, local links and full-project measurements. The script checks records and cannot certify user outcomes.

## Phase 0 — Stabilization and real-world validation

See [package checks](PREVIEW6.md) and [field checks](FIELD.md).

| Requirement | Evidence and remaining work |
| --- | --- |
| Publish updated desktop binaries containing Deep Read | Published Preview 6. Verified three packaged CLIs, Linux desktop startup and all six public assets. |
| Resolve outstanding regressions after the framework upgrade | [Native desktop probes](../../benchmarks/clipboard/README.md) passed on Windows, macOS and Linux. Linux verified OS keystrokes and AT-SPI text. Windows and macOS used egui events. Linux visual review found and fixed a Code overlap. Other platforms and screen-reader use still need review. |
| Implement repeatable real-project benchmarks | [Hosted checks](../../benchmarks/field/results/afff7c96/README.md) indexed all ten projects and found all ten unqualified definitions in the first 20. Next.js used a 10 GiB address-space cap. [Linux revision 9](FIELD-RESULTS.md#revision-9-under-4-gib) passed all ten under 4 GiB, including three warm learns per project. Next.js previously failed at that limit. A [second 4 GiB pass](RECHECK.md) confirmed all 30 ranks. [Twenty repetitions per project](FIELD-RESULTS.md#twenty-repeats-under-4-gib) matched all 200 ranks and warm counts. All 20 scale anchors matched. [Optimized desktop probes](DESKTOP-SCALE.md) checked four sizes through five million lines. The slowest open exceeded 100 ms in one of three large runs. |
| Test main workflows with actual developers | External. Run the [consent-based study](study/README.md) with five people in each of the three groups. |
| Identify the most confusing interactions | External. Record hesitation, missed evidence and wrong jumps during the study, then rank by observed impact. |
| Establish a reliable release pipeline | All eight Preview 6 jobs passed with the updated downloader. The Linux recovery drill rejected a truncated download and restored a working package. |
| Review existing feature duplication | The overlap audit identified shared buffers, duplicated labels and reusable evidence sources. Revisit after the next navigation changes. |
| Establish agreement with the original author about the project's direction | External. Both maintainers must agree on contribution scope, branding, releases and ownership. |

## Phase 1 — Product consolidation

See the [shell probes](../../crates/gui/src/shell_probe.rs) and [palette guide](HANDOFF.md#using-the-command-palette).

| Requirement | Evidence and remaining work |
| --- | --- |
| Six-destination navigation | Toolbar and palette expose the six destinations. All six opened by mouse in a loaded project at 760×480. [Native Linux keyboard checks](https://github.com/hassanraza-ai/repowalk/actions/runs/52923952327) verified the palette name, focus and text plus exactly one active destination after each of six keyboard jumps. Assess destination announcements with screen-reader users. |
| Shared selection and navigation state | Probes cover ten reading stops, dirty buffers and branching history. [Restart checks](HANDOFF.md#reopen-a-project-at-the-last-selection) cover the active clean selection, explicit jumps and diagram tabs. All 30 ordered destination pairs preserved a dirty document and line in the headless probe. Root window close requests prompt for unsaved documents. Linux verified keyboard focus and clean Alt+F4. [Native Alt+F4](https://github.com/hassanraza-ai/repowalk/actions/runs/52922797153) preserved the edit on cancellation and left disk bytes unchanged on discard. |
| Universal inspector | Inspect current selection opens over all six destinations with pin comparison, local explanation, references, source and Atlas jumps. |
| Consistent visual design system | The shell uses shared theme tokens. [Inspected six destinations](../../benchmarks/clipboard/README.md#minimum-window-visual-review) in both themes at 760×480 on Linux. Verified Code scrolling and dark palette focus. Check other scales and larger projects. |
| Progressive technical depth | Depth changes retain the selected expression. Review and journeys adapt plain guidance and technical evidence. |
| Unified search and command palette | Ctrl+K opens commands, files and symbols. `here:` scopes symbol results to the open file. [Whole-name scoring and CLI file scoping](SEARCH.md) address two full-tree misses. [500,000-symbol measurements](../../benchmarks/field/results/afff7c96/README.md) include scoped and global queries. [Rank comparison](../../benchmarks/search/README.md) preserves scores and order. Repeated sidebar frames reuse labels. [Independent checks](SEARCH.md#bounded-search-verification) preserved all five hit lists. [Stateless scoring](SEARCH.md#ascii-prefix-and-path-scoring) reduced broad query medians. Both broad p95 values still exceeded 100 ms. [CLI explain](../../REFERENCE.md#cli) matched [ten body lines](../../benchmarks/locations/README.md) to the correct declaration. |
| Better onboarding | Starting questions and project entry points are available. Measure first successful investigations without coaching. |
| Remove redundant interface elements | Code now dedicates the extra toolbar space to source. The [760×480 navigation test](../../crates/gui/src/shell_probe.rs) checks that Atlas, Graph, Flow and Diagrams remain available under Explore. |

## Phase 2 — AI change review

See the [desktop and CLI review guide](REVIEW.md).

| Requirement | Evidence and remaining work |
| --- | --- |
| Working-tree and branch comparisons | Working tree, index and Git revisions are selectable. Preserve snapshot identity for every new evidence source. |
| Behavioral change detection | Review pairs qualified declarations, highlights simple parameter defaults, handles named arrows and marks incomplete scans. Review distinguishes try, handler, normal completion and finally contexts. Regression tests cover early return and throw. |
| Change impact | CLI `impact --evidence` separates exact and inferred counts along a witness. review-pr --impact includes bounded witnesses and confidence counts in Markdown and JSON. |
| New dependency identification | Review compares npm, Composer, [Cargo and Python TOML](REVIEW.md#review-toml-manifests) and [simple requirements](PYTHON-REVIEW.md). Indirect resolution remains unknown. |
| Review against an original prompt | Desktop and CLI flag possible English prohibitions, including unmatched lines. Mixed clauses link the first matching finding or label path-only evidence. Conflicts still require review. |
| Visual before-and-after comparisons | Before and after source and project maps are available. Refresh keeps uniquely matching paths, renames and unchanged hunk bodies. Ambiguity resets the hunk. |
| Exportable review reports | PR Markdown and JSON include per-file added-line counts, up to 100 zero-hit locations, source links and evidence limits. Verified JSON and Markdown against coverage.py LCOV. |

## Phase 3 — Feature and execution understanding

See [Feature Explorer](FEATURES.md) and the [local path evaluator](../../crates/core/src/reader/paths.rs).

| Requirement | Evidence and remaining work |
| --- | --- |
| Framework-aware route discovery | Literal registrations include Django and Go. [Same-file Express and FastAPI mounts](https://github.com/hassanraza-ai/repowalk/actions/runs/52941946659) support two literal levels and retain both mount lines. Dynamic registrations remain uncertain. |
| Feature Explorer | Local group corrections persist. By handler groups same-file callbacks. Test gaps identifies missing path and method evidence with source jumps. |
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
| Program slicing | Local inputs, uses, guards, two-slice comparison and CLI are available. Plain unconditional local replacements stop alias tracing. Conditional and self-referential writes retain possible inputs. |
| Cross-function value tracing | Values can follow a direct argument or inspect the inputs of a simple returned name. Trace uses in caller follows a simple return to subsequent uses of its exact binding and rejects changed buffers. |
| State transitions | Field inspection lists guarded direct writes across methods in the same class or Rust impl. |
| Object lifecycle inspection | Values links local construction, mutation, passing, return and possible disposal with guards. Aliases and cross-method ownership remain uncertain. |
| Data lineage | Trace indexed value links exact saved uses to assignment, argument, return and storage evidence. Previous value retains up to 100 hops. |
| Database structure visualization | Open SQL schema and CLI schema inspect one DDL file. Foreign key navigation includes Back, source lines and unresolved targets. [Composite foreign keys](FEATURES.md#inspect-a-sql-schema) preserve column order. Migration replay remains unsupported. |
| Enhanced type resolution | Receiver checks and local definitions support some jumps. Sibling tests cover TS implements, overloads and union uncertainty, plus Python self and decorated methods. |
| Optional language-server integration | VS Code offers per-invocation installed providers for definitions, types, references, implementations and overloads in trusted projects. Parser tools remain independent. Verified the bundled TypeScript definition provider in VS Code 1.151.1 on Linux. |

## Phase 5 — Project intelligence and integrations

See [Notebook](MEMORY.md), [local history](../../crates/gui/src/atlas/review.rs) and [model controls](../../crates/gui/src/atlas/assistant.rs).

| Requirement | Evidence and remaining work |
| --- | --- |
| Project Memory | Notebook flags explicit decisions and explanations on changed or missing files. Verify stale evidence handling with users. |
| Git history intelligence | Review follows the selected Code line at a matching HEAD buffer. History and Today rank churn, co-changes and author concentration. Health combines complexity, exact test links and file-level change frequency. |
| VS Code extension | [Local extension](../../editors/vscode/README.md) opens indexed lines, traces selected identifiers and shows local reports. Copied Notebook stops can reopen a selected range. Explain Selected Code supports multiline ranges. Verified the selection command in a live Linux extension host. |
| Read-only MCP server | [Snapshot server](../../integrations/mcp/README.md) serves all ten tools via `repowalk serve --mcp` with Python 3.10+. A local stdio test uses an actual index and value export. Feature lookup uses paths and names. Python MCP SDK 2.4.1 verified initialization, ten tools and definition lookup. |
| GitHub pull request import | CLI `review-pr` reads endpoint metadata offline and exports exact blob links. Desktop Import PR accepts a local GitHub event or PR file through the same parser. |
| CI reports | Desktop reads selected LCOV records. CLI `review-pr` accepts revision-matched test totals and LCOV. Branch records are counted separately from line hits. Excluded lines and branches both count as unmatched records. Code, Review and PR reports distinguish taken, zero, unreached and unavailable evidence. |
| Shareable guided investigations | Notebook exchanges ordered, note-free anchors. Checks include version, indexed path and UTF-8 boundaries. [Native clipboard transfer](../../benchmarks/clipboard/README.md) passed on Windows, macOS and Linux. [Live Linux transfer](https://github.com/hassanraza-ai/repowalk/actions/runs/52925554704) verified Notebook validation and copy through to the exact selection in VS Code 1.151.1. |
| Improved optional model integration | Model controls include prompt review and citation checks. Ask about selection distinguishes locations, selected source only and related evidence. Offline workflows remain independent. |
