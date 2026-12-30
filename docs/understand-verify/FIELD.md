# Field checks

Run from a RepoWalk checkout with 487ebd1 in its history. Pass a Flask clone containing the 3.1.2 release. The probe reads the exact blobs with git cat-file. It does not change the working trees, execute project code, read the index cache or contact a model.

```sh
cargo run --locked -p repowalk-core --example field_check -- . /path/to/flask
cargo test --locked -p repowalk-gui deep_read
```

| Question | Expected evidence | Failure |
| --- | --- | --- |
| Which follow receives the destination? | RepoWalk atlas/mod.rs L93, spatial.rs L34, Map, second argument id maps to to | Same-named Atlas method, wrong parameter or unknown |
| Does a cached message require another session pop? | Flask helpers.py L384–385, false excludes pop, true admits it | Guard missing or inverted |
| Will I lose my place? | Desktop probes return to the same selection after cross-file navigation and retain a dirty buffer through ten jumps | Lost selection, history or draft |

Timings in field_check include parsing and querying those blobs. Use the frame test in [Deep Read validation](../deep-read/VALIDATION.md) for app frames. Never treat these probes as user research.

## Overlap audit

Keep one active document and history. Code and Summary already share buffers. The top-level Changes and Saved controls overlap the terms Review and Notebook. Keep their persisted enum values for existing sessions. Code currently competes with Graph inside Explore. Promote it to a primary destination and keep the old shortcuts. Use the existing Atlas evidence finder, graph, runtime and project journal as sources for feature or review views. Do not create independent copies of those indexes.

## Participant protocol

Use five participants per group in section 21. Obtain consent, use disposable copies of public examples, and alternate baseline and candidate order. Ask each person to find the entry point, follow a named value, explain why an operation might be skipped, identify a planted behavior change and return to the original expression. Ask which claims are observed versus inferred. Do not coach during the timed segment. Record anonymous group, task, commit, time to first correct answer, completion time, hints, wrong jumps, unexpected navigation resets and source citation. Count an assisted completion separately. Report numerators and denominators by group alongside the proposed thresholds. No participants have been recruited.

## Governance discussion

Before shared branding or commercial work, confirm preferred upstream contribution scope, naming, signing responsibility, issue triage and maintenance ownership with the two maintainers. This checklist records questions, not an agreement.
