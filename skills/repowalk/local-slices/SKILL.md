---
name: local-slices
description: Use when extending the Code reader's local assignment slices or exposing them to another client.
---

Keep source identity in the parsed document. Start with one exact identifier and follow the existing binding groups. Walk inputs and outputs independently so a shared input does not bring unrelated consumers into a combined slice. Preserve source order and mark guard sites, errors and traversal limits. Treat all results as candidates.

Filter the transient visible rows only. A new anchor, buffer change or pane change must restore the existing fold map. Verify shadowing, repeated names, unrelated consumers and the row restoration path with `cargo test --workspace --locked slice`.
