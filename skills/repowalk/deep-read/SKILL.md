---
name: deep-read
description: Use when modifying RepoWalk source spans, reader navigation, condition filtering, or a source-to-parameter jump.
---

# Source evidence and reader continuity

Read docs/deep-read/HANDOFF.md for the tested checkpoint. The implementation lives in crates/core/src/reader and crates/gui/src/text/reader. Preserve the frozen model in crates/core/src/model.rs.

- A byte range belongs to a specific buffer. Translate a displayed character with Document::byte. Keep one-based display lines and exclusive end offsets. Never apply a previous selection to a different file version.
- A syntax tree owns its nodes. Cache byte ranges, not tree handles or borrowed text. Keep heavy analysis away from the render loop. Discard detached background results.
- Capture a navigation stop in atlas/workspace/history.rs. A move inside a token or a drag should not add intermediate stops. Keep dirty buffers in the editor. Persist only locations, status and user notes.
- Use the current tree for guards, binding scopes and positional arguments. Compare the destination signature before offering a mapped parameter. An indirect call may share the spelling of a top-level definition. Stop at unresolved boundaries.
- A conditional path describes possible effects in source order. Ordered input events belong to a recording. A line hit is separate evidence. Keep these views labeled.
- Reproduce the example with the field call in Atlas::go. Check the different meanings of id across Map::follow and Map::link, a skipped inner branch, and Back.
- Run cargo test --locked -p repowalk-core reader:: and cargo test --locked -p repowalk-gui deep_read. Recheck the benchmark with cargo run --locked -p repowalk-core --example bench_reader.
- Before making latency claims, run cargo test --release --locked -p repowalk-gui deep_read_frame_profile -- --ignored --nocapture. Report the build profile, sample size and timing boundaries. A syntax lookup alone does not measure a desktop jump.
