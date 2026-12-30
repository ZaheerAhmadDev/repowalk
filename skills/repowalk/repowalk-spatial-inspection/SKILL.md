---
name: repowalk-spatial-inspection
description: Use when changing Inspector's growing dependency map, node placement, evidence hit targets or graph captions at different zoom levels.
---

# Testing Inspector and Graph

- Keep the scene in the active Atlas. Key positions by catalog node ID and edges by ordered endpoint IDs. A display name may belong to multiple symbols.
- Derive neighbors from the current filtered View. Handle a click on a low-ranked list entry before leaving the old View so its supporting evidence stays attached.
- Add slots only for new nodes. Check that a shared callee keeps its position, that cycles terminate and that earlier siblings remain visible after a caller expands. Camera adjustments should apply to the entire scene.
- Keep rendering and interaction in the same transformed coordinates. An embedded toolbar must leave the parent cursor below the full canvas.
- Check both the egui_graphs label and the custom display after an update. A payload-only assertion misses placeholders that appear at full zoom.
- Run `cargo test --locked -p repowalk-gui inspector_caller_expands` and `cargo test --locked -p repowalk-gui full_zoom_keeps`. Check the live graph with Ctrl+scroll and verify a retained edge opens the source.
