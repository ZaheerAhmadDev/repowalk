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

## Check Express and FastAPI routes

Add local Git repositories containing Express v5.1.0 and FastAPI 0.115.12 after the original two arguments. The longer invocation also runs the RepoWalk and Flask checks.

```sh
cargo run --locked -p repowalk-core --example field_check -- . /path/to/flask /path/to/express /path/to/fastapi
```

The example reads two pinned blobs into a fresh temporary directory, indexes only those files, scans them with Feature Explorer’s discovery code and removes the directory. It does not load dependencies or run the servers.

| Question | Evidence to verify | What stays unknown |
| --- | --- | --- |
| Who checks access to the Express edit route? | [GET on line 78](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/examples/route-middleware/index.js#L78) names `loadUser` on line 25 then `andRestrictToSelf` on line 36. | The final anonymous handler has no named target. DELETE on line 82 has a named loader, a factory call and an anonymous handler. The last two must remain gaps. |
| Do two FastAPI routes with one dependency share a handler? | [The decorators on lines 14 and 19](https://github.com/fastapi/fastapi/blob/628c34e0cae200564d191c95d7edea78c88c4b5e/docs_src/dependencies/tutorial001.py#L14-L21) map to `read_items` on line 15 and `read_users` on line 20 respectively. | `common_parameters` is a dependency. Neither decorator identifies it as the handler. Runtime injection is outside this check. |

The four-project probe passed in the cloud on 2026-12-30. It verified the two original reader answers, four route sites, four unique local definitions and three intentionally unresolved callback positions. The two-file Express and FastAPI index, scan and assertions took 84.5 ms in one debug run. This timing excludes checkout, blob reads and setup. It covers selected files only and provides no estimate of full-project indexing or human navigation time.
