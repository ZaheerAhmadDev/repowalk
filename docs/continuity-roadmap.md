# Workspace continuity and clarity

Base `69d7425` on the user's fork. Work on `revamp/inspection-continuity`. Update this file and the board task as each group lands. Preserve source navigation, existing tab capabilities, unsaved buffers, exports, theme, reduced motion, and local-only operation.

| Area | Problem | Deliverable and verification | State |
| --- | --- | --- | --- |
| Navigation | Inspector replaces callers when focusing a new node. Returning from other views loses context. | Show the path taken separately from filesystem breadcrumbs. Restore earlier and later hops, inspector tabs and map state. Add repository-scoped back/forward across workspace destinations. Test cross-file visits, branching history and reset. | Implemented. Branching, cross-file and dirty buffer probes passed. |
| Open | A generic folder picker is hard to discover and opens nested paths as separate projects. | Offer local Git working tree discovery from a picked folder, including nested folders and linked worktrees. Keep normal folder opening. Respect dirty buffers and cancellation. | Implemented. Nested and linked checkout resolution tested. |
| Health | A small overview and disconnected lists provide little prioritization. | Add actionable ranked risks, evidence, dependency cycles, coverage of resolution, source jumps and filters. Reuse indexed metrics. Check empty and real projects. | Implemented. Rendered Flask report and checked source navigation. |
| Diagrams | Five canvases lack consistent visual feedback and orientation. | Improve hierarchy, focus and camera feedback on Control flow, Types, Modules, Directory and File links. Preserve hit testing and manual layout. Respect reduce motion. | Implemented. Native tab checks pending. |
| Flow | Setup competes with playback. It is hard to tell what to do next. | Clarify trace, wave and feature journeys, show progress and context, remove idle chrome, keep per-tab state. | Implemented. Verified the guided three-step path on Flask. |
| Shell and identity | Stray squares, repeated actions and unclear boundaries. Default app icon. | Fix missing glyphs and remove low-value controls. Apply the existing RepoWalk brand mark to the app and desktop packaging. | Verified 512px X11 icon against site branding. Added Windows resources, Mac bundle icon and Linux PNG. Native Windows and Mac testing still required. |
| QA | Regressions appear on real projects. | Run fmt, locked tests, Clippy and native GUI smoke tests on sample and Flask. Record evidence and limits. | Planned |
