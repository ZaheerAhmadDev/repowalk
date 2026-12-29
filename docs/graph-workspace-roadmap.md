# RepoWalk desktop redesign and release map

Baseline `422126c`. Work on `revamp/graph-workspace`. This is the implementation checklist and handoff. Use the current branch tip for the latest checkpoint. Keep source navigation, confidence labels, caps, exports, editing, offline operation, optional model controls and saved work intact.

## Audit and delivery order

| Step | What breaks down | Implementation and acceptance check | State |
| --- | --- | --- | --- |
| A | Dense Graph draws up to 400 overlapping captions, with a horizontal pile in Layered and a knot in Force. Eight anonymous dots and several rows of filters compete for attention. | Give large graphs a navigable overview and deterministic, readable local neighborhoods. Keep full Force and Layered modes, clusters, tracing, filters, folder navigation and manual camera controls. Make the active scope, ties and truncation explicit. Check Flask 3.1.2 and a small repo. | Implemented with regressions for stale focus and narrow windows |
| B | Control flow, Types, Modules, Directory and File links each draw different canvases. Long or wide diagrams can leave the viewport with no easy return. | Share camera controls, centered zoom and a fit/recovery action across the five diagrams. Distinguish camera operations from resetting manual arrangement. Check hit testing and preserve selection and source links. | Implemented for all five diagrams and Flow. Card geometry adjusted after capture |
| C | Flow endpoints, stage controls, graph filters, document tabs, Atlas actions and review controls have inconsistent spacing and hierarchy. | Group related controls, unify boundaries, remove redundant chrome, keep actions reachable as space shrinks. Improve chain and wave reading and navigation. Check small widths and both themes. | Implemented, checking narrow windows |
| D | Overview, Changes, Health, Saved, Text, Read, sidebar, inspector, notes, search, dialogs and settings share faint borders, scattered secondary actions and small targets. | Establish shared typography, container and control rules. Apply them across the shell and high-traffic panels. Preserve Compact, scale, reduced motion and keyboard navigation. Check real screenshots, correct clipping. | Implemented, checking light theme |
| E | Users must install Rust to launch the app. | Produce Linux x86-64, Windows x86-64 and macOS (Apple silicon and Intel) downloads with desktop and CLI binaries, a sample, license, instructions and checksums. Validate clean extractions and provide download links. Document signing and test limits. | Linux, Windows and Intel Mac trial passed. Rebuild with narrow window fixes |
| F | Several renderer regressions were only visible in a large real checkout. | Add layout and interaction tests. Run format, tests, lint, smoke captures on Flask and a fixture. Record evidence and platform limits. | Planned |

## Reproduction and handoff

- Use the GUI HCI skill and the current source in crates/gui/src. Inspect graph/render.rs, diagrams/interact.rs, flow, theme.rs and app.rs first. No new runtime dependency is required for the UI.
- Compare Graph on the same checkout with the same filters. A selected symbol and its direct callers must be reachable even when an overview is capped. Check sparse and empty results. Never promote a name match to an exact call.
- Verify with `cargo fmt --all -- --check`, `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Package from committed sources. Publish only on the fork. Keep the existing Pages videos and upstream history intact.
