---
name: snapshot-dependencies
description: Use when adding a manifest format to the local change review checklist.
---

Compare the two already loaded snapshots in `changes::packages`. Use the old path on the base side of a rename. Absence is an empty set. A present but unreadable manifest leaves the comparison unknown. Never treat a parse error as mass additions or removals.

Group declarations by package name before comparing scopes. Keep specifications private. They can contain credentials. Do not invoke a package manager or read unrelated manifests. Present imports separately and preserve deterministic ordering for exported reports.

Run `cargo test --locked -p repowalk-core changes::` and check a staged manifest after changing the working file. Its report must still describe the stage.
