# Workspace continuity and clarity

Base `69d7425` on the user's fork. Work on `revamp/inspection-continuity`. Update this file and the board task as each group lands. Preserve source navigation, existing tab capabilities, unsaved buffers, exports, theme, reduced motion, and local-only operation.

| Area | Problem | Deliverable and verification | State |
| --- | --- | --- | --- |
| Navigation | Inspector replaces callers when focusing a new node. Returning from other views loses context. | Show the path taken separately from filesystem breadcrumbs. Restore earlier and later hops, inspector tabs and map state. Add repository-scoped back/forward across workspace destinations. Test cross-file visits, branching history and reset. | Implemented. Shared history also restores graph filters and layout. Branching, narrow graph and dirty buffer probes passed. Repeated visits to the same caller collapse in the Inspector trail. |
| Open | A generic folder picker is hard to discover and opens nested paths as separate projects. | Offer local Git working tree discovery from a picked folder, including nested folders and linked worktrees. Keep normal folder opening. Respect dirty buffers and cancellation. | Implemented. Nested and linked checkout resolution tested. |
| Health | A small overview and disconnected lists provide little prioritization. | Add actionable ranked risks, evidence, dependency cycles, coverage of resolution, source jumps and filters. Reuse indexed metrics. Check empty and real projects. | Implemented. Rendered Flask report and checked source navigation. |
| Diagrams | Five canvases lack consistent visual feedback and orientation. | Improve hierarchy, focus and camera feedback on Control flow, Types, Modules, Directory and File links. Preserve hit testing and manual layout. Respect reduce motion. | Implemented. Checked all five views on Flask. Compact type layout and shorter legends added after review. |
| Flow | Setup competes with playback. It is hard to tell what to do next. | Clarify trace, wave and feature journeys, show progress and context, remove idle chrome, keep per-tab state. | Implemented. Verified the guided three-step path on Flask. External traces rewind only the trace tab. |
| Shell and identity | Stray squares, repeated actions and unclear boundaries. Default app icon. | Fix missing glyphs and remove low-value controls. Apply the existing RepoWalk brand mark to the app and desktop packaging. | Verified 512px X11 icon against site branding. Added Windows resources, Mac bundle icon and Linux PNG. Native Windows and Mac testing still required. |
| QA | Regressions appear on real projects. | Run fmt, locked tests, Clippy and native GUI smoke tests on sample and Flask. Record evidence and limits. | Passed on Linux. 554 tests passed, 4 ignored. Formatting and strict Clippy passed. |

## Review and handoff

[Follow a call through Flask](continuity-guide.md) includes twelve screenshots of the Linux desktop. Start at `src/flask/app.py` and follow `ensure_sync` to `async_to_sync`. Return through Inspector and check the active tab. In the sample fixture, the automated equivalent follows `main` to `helper` to `greet` and back.

- `atlas/workspace/history.rs` owns the 100-entry per-repository history. The Inspector trail is a projection of that history. View changes can return to the same symbol. The trail collapses these repeats.
- `health/review.rs` reads indexed data once per Health cache rebuild. Confidence and unread-variable counts describe the index. Missing edges and dynamic dispatch can affect results.
- `diagrams/motion.rs` owns animation timing and arrow geometry. `flow/guide.rs` chooses a deterministic example from the open repository. Example paths may include name-only matches.
- `site/media/mark.svg` is the icon source. The 512-pixel PNG feeds the native viewport and macOS bundle. Windows builds use the multi-resolution ICO through the resource compiler, configurable with `RC`.
- Preview locally with `cargo run --locked -p repowalk-gui -- fixtures/sample`. The branch changes the desktop application. Existing release assets remain unchanged.

### Validation scope

The Linux X11 window's icon matched the bundled PNG pixel for pixel. Packaging smoke tests used stub binaries to check the archive contents, Mac plist and ICNS data, Linux icon and font notices. The Windows ICO contains 16, 32, 48, 64 and 256 pixel sizes. Before publishing a release, run native packaging and launch tests for Windows and macOS, including the Windows SDK resource compiler and macOS bundle signing. The screenshots are from development builds during this change.

Verified at `28d0f5c` with `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`. The desktop smoke test used Flask. The sample was exercised by the headless GUI probes.
