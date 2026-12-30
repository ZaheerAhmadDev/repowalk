---
name: repowalk-navigation-history
description: Use when adding a RepoWalk destination, Inspector action, or graph interaction that needs to survive Back and Forward.
---

# Navigation across views

1. Identify the stable destination in `crates/gui/src/atlas/workspace/history.rs`. A file plus a source line, an Atlas node ID, and a Flow tab have different identities. Keep zoom and transient controls in the current visit.
2. Capture the final state at the end of the frame. Check whether the shared selection updates on the next frame. For Connections, the center ID identifies the destination while the selection catches up.
3. Restore through the existing source and tab APIs. Keep editor buffers, threads, indexes and built networks outside visit data. Match the active graph cache to its build signature before reusing it.
4. Preserve the active Inspector tab across preview loads. Keep source line links separate from neighbor navigation. A visit trail can include unrelated searches and jumps, so never treat it as evidence of a call.
5. Test two consecutive hops, Back, Forward, a new branch from the middle, a dirty file, and adoption of another repository. Use `cargo test -p repowalk-gui --locked shell_probe` and exercise the 760-point layout.
