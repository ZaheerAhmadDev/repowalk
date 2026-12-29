# RepoWalk desktop redesign and release map

Baseline `422126c`. Work on `revamp/graph-workspace`. This is the implementation checklist and handoff. Use the current branch tip for the latest checkpoint. Keep source navigation, confidence labels, caps, exports, editing, offline operation, optional model controls and saved work intact.

## Audit and delivery order

| Step | What breaks down | Implementation and acceptance check | State |
| --- | --- | --- | --- |
| A | Dense Graph draws up to 400 overlapping captions, with a horizontal pile in Layered and a knot in Force. Eight anonymous dots and several rows of filters compete for attention. | Give large graphs a navigable overview and deterministic, readable local neighborhoods. Keep full Force and Layered modes, clusters, tracing, filters, folder navigation and manual camera controls. Make the active scope, ties and truncation explicit. Check Flask 3.1.2 and a small repo. | Implemented with regression tests for stale focus and narrow windows |
| B | Control flow, Types, Modules, Directory and File links each draw different canvases. Long or wide diagrams can leave the viewport with no easy return. | Share camera controls, centered zoom and a fit/recovery action across the five diagrams. Distinguish camera operations from resetting manual arrangement. Check hit testing and preserve selection and source links. | Implemented for all five diagrams and Flow. Card geometry adjusted after capture |
| C | Flow endpoints, stage controls, graph filters, document tabs, Atlas actions and review controls have inconsistent spacing and hierarchy. | Group related controls, unify boundaries, remove redundant chrome, keep actions reachable as space shrinks. Improve chain and wave reading and navigation. Check small widths and both themes. | Verified at narrow and desktop widths |
| D | Overview, Changes, Health, Saved, Text, Read, sidebar, inspector, notes, search, dialogs and settings share faint borders, scattered secondary actions and small targets. | Establish shared typography, container and control rules. Apply them across the shell and high-traffic panels. Preserve Compact, scale, reduced motion and keyboard navigation. Check real screenshots, correct clipping. | Checked light and dark with both density presets |
| E | Users must install Rust to launch the app. | Produce Linux x86-64, Windows x86-64 and macOS (Apple silicon and Intel) downloads with desktop and CLI binaries, a sample, license, instructions and checksums. Validate clean extractions and provide download links. Document signing and test limits. | Linux and Windows extracted and verified. Universal Mac verification pending. |
| F | Several renderer regressions were only visible in a large real checkout. | Add layout and interaction tests. Run format, tests, lint, smoke captures on Flask and a fixture. Record evidence and platform limits. | 545 passed, four ignored. Formatting and Clippy clean. |

## Reproduction and handoff

- Use the GUI HCI skill and the current source in crates/gui/src. Inspect graph/render.rs, diagrams/interact.rs, flow, theme.rs and app.rs first. No new runtime dependency is required for the UI.
- Compare Graph on the same checkout with the same filters. A selected symbol and its direct callers must be reachable even when an overview is capped. Check sparse and empty results. Never promote a name match to an exact call.
- Verify with `cargo fmt --all -- --check`, `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Package from committed sources. Publish only on the fork. Keep the existing Pages videos and upstream history intact.

## Checkpoints

- The audit landed in `e014381`, followed by the platform expansion in `f018f27`. The packager landed in `0b167cf`.
- `e2439bb` added Connections, directional edges, wrapped layers and caption placement. `794fb80` added shared camera actions, playback following, density-aware controls and tab changes.
- `d87dfaf` refined Atlas, Directory and search. The first release candidate stayed unpublished after the visual checks below.
- `ad92af8` fixes stale Atlas focus, narrow outgoing cards and overlapping diagram labels. This candidate was superseded when the sample exposed bare paths on file imports.
- Flask 3.1.2 in the test checkout has 229 files. With calls and imports enabled, the graph includes 1,020 filtered nodes before overview sampling. The two overview renderers label their 400-node limit. Manual test sequence is Overview → Explore dependencies → Graph → Layered → Force → Connections, then Diagrams. Repeat at narrow width and with a small project.
- Branch CI passed on the explicit zero-span guard in `60fcb60`. Native screenshots cover Flask in both themes and the six-file built-in fixture. See the [illustrated walkthrough](desktop-walkthrough.md).
- Release target `desktop-v2.1.0-preview.3` handles indexed bare paths and stages checksummed assets independently for each OS. Build jobs are read-only. The attach job only adds assets to a matching draft. Check all three packages covering four platform targets before publishing.
- [Preview 3 release build](https://github.com/hassanraza-ai/repowalk/actions/runs/52477247909) targets `e1336f2`. Both [tag CI](https://github.com/hassanraza-ai/repowalk/actions/runs/52477247685) and [branch CI](https://github.com/hassanraza-ai/repowalk/actions/runs/52477224263) passed. The downloaded Linux archive passed SHA-256, library loading, CLI map and a desktop test of the sample import cycle. The two sample shots come from that extraction.
- GitHub could not allocate either single-architecture Mac runner. The combined job initially stopped at the architecture verification command. The corrected [universal build](https://github.com/hassanraza-ai/repowalk/actions/runs/52483468148) preserves the executables before signing. The universal Mac workflow runs on a separate Intel label. It checks out the same tag, combines both architectures, verifies both executable slices and the bundle signature, then tests the extracted CLI. It only attaches to a matching draft.
