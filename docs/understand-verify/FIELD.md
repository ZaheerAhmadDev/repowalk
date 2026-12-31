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

The [offline study kit](study/README.md) includes moderator prompts, a blank observation template and group-level scoring.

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

## Six additional source baselines

Place local clones named `ripgrep`, `django`, `react`, `next.js`, `excalidraw` and `prometheus` under one directory. Each must contain the pinned revision in [the manifest](field_cases.json). Run `python3 -B docs/understand-verify/field_sources.py /path/to/clones`. The [script](field_sources.py) reads Git objects and stops on a mismatch.

| Project | Question | Evidence |
| --- | --- | --- |
| ripgrep 14.1.1 | Where does main send the parsed arguments? | [Lines 43, 44, 77](https://github.com/BurntSushi/ripgrep/blob/4649aa9700619f94cf9c66876e9549d83420e16c/crates/core/main.rs#L43) |
| django 5.1 | Do both response paths call the middleware chain? | [Lines 136, 140, 152, 162](https://github.com/django/django/blob/373cb3037fe4e67adbac9ac43340391e859aa957/django/core/handlers/base.py#L136) |
| react v18.3.1 | Does useState delegate to the dispatcher? | [Lines 80, 84](https://github.com/react/react/blob/f1338f8080abd1386454a10bbf93d67bfe37ce85/packages/react/src/ReactHooks.js#L80) |
| next.js v14.2.0 | Which handler returns the people collection? | [Lines 5, 9](https://github.com/vercel/next.js/blob/774563f2b994ae9686b8ec68b506a6ef3d7c9756/examples/api-routes/pages/api/people/index.ts#L5) |
| excalidraw v0.17.6 | Which two bindings lead to the canvas pointer-down handler? | [Lines 1147, 1336, 4593](https://github.com/excalidraw/excalidraw/blob/0dbd2a39319d41fda37b2945dea0dcbd58d6a564/src/components/App.tsx#L1147) |
| prometheus v2.53.0 | How does the HTTP server deliver errors and respond to cancellation? | [Lines 585, 622, 623, 627, 629, 630](https://github.com/prometheus/prometheus/blob/4c35b9250afefede41c5f5acd76191f90f625898/web/web.go#L585) |

Each tag and commit returned identical text for the selected file. The source checks establish expected answers for later navigation tests. They do not exercise RepoWalk indexing, prove runtime behavior or measure whole-project performance. The Next.js example covers a backend endpoint only.

## Pinned definition check after the script indexing fix

The Linux debug CLI built with aea3ef3 returned the expected path, line and symbol first on all ten **isolated files** from the [pinned manifest](../../benchmarks/field/targets.json). For each entry, copy only the named blob at the exact commit into a new directory under its original relative path. Run `repowalk find SYMBOL DIRECTORY` and compare the first row with the manifest. This exercises source parsing and lookup without executing project code. Competing definitions elsewhere in the repository are absent.

React's Flow-marked ReactHooks.js now resolves useState at line 80. The initial Excalidraw run exceeded a ten-second timeout. A retry took 14.164 seconds wall time to return handleCanvasPointerDown at App.tsx line 4593 and the cached query took 0.101 seconds. These are individual debug runs on a shared Linux machine under load. They are unsuitable as release budgets.

The earlier [whole-project run](https://github.com/hassanraza-ai/repowalk/actions/runs/52902731099) reported four passes (Flask, Express, ripgrep, Django) and three misses (RepoWalk, FastAPI, React) before interruption. That run predates the script fix. Consult the [separate field workflow](https://github.com/hassanraza-ai/repowalk/actions/workflows/repowalk-field.yml) and UV-FIELD-MEASURE for full-project and scale results. Do not extrapolate the ten isolated matches to entire repositories.
