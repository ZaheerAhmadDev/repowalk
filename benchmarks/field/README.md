# Field benchmarks

Measure cold indexing, repeated cache refresh and exact source lookup on the ten projects in [section 18](../../docs/understand-verify/PLAN.md#18-test-against-real-projects-systematically). This suite complements the existing [question-based checks](../../docs/understand-verify/FIELD.md). A correct search hit cannot establish that someone understands a control path.

## Run

Use Linux or macOS, Python 3.10+, Git and a trusted release build of the RepoWalk CLI. Put local clones under a single parent directory, named as shown below. Each clone must already contain the commit and its blobs. The checkout branch and uncommitted edits are irrelevant.

```sh
cargo build --locked --release -p repowalk-cli
python3 -B benchmarks/field/test_run.py
python3 -I -B benchmarks/field/run.py /path/to/clones \
  --cli target/release/repowalk --repeat 20 > field-results.json
```

Use `--only flask` to try one clone. Repeat `--only` to select a subset. The default is five repetitions. The full set, repeat count and CLI version are recorded with the report. Record your local RepoWalk commit, CPU model, available memory, filesystem type and power mode alongside the report when comparing machines. Run without other builds. Inspect any paths in error messages before sharing the JSON.

## What is measured

1. Read a pinned Git tree and copy regular blobs to a fresh temporary directory. Skip symlinks, submodules, unsafe paths, Git internals and existing RepoWalk caches. No clone is modified, no target code runs and no Git hooks or checkout filters are required. Allow up to 4 GiB for the source snapshot plus analysis caches. The directory is cleaned after each project.
2. Check the pinned definition landmark. Start a separate worker to measure one `learn` with an empty RepoWalk cache. The OS file cache may already be warm. Extraction and worker startup are excluded.
3. Repeat `learn` on the same directory. Check that file and symbol counts stay consistent. Run `find --json --limit 20` for the expected symbol. Check the exact repository-relative path, one-based line and definition ID on each repetition. A file hit or a same-named symbol elsewhere cannot pass.
4. Report end-to-end CLI wall time in milliseconds including process startup, cache loading and output. The report includes sorted samples, medians and nearest-rank p95. With fewer than 20 samples p95 is the maximum. Peak memory is the maximum child resident set size reported by the OS, in KiB, across samples in that group. It excludes the Python driver and does not estimate concurrent process-tree usage.

The runner writes progress to stderr, JSON to stdout, and exits nonzero for any miss or error. A **miss** means unstable counts, an absent top-20 definition or a changing rank. **Error** means the benchmark could not evaluate a case. Check the pin, filesystem and CLI version first. A shallow clone without the object is an error. No projects are silently removed from an all-project report.

## Pinned lookups

The full object IDs and paths live in [targets.json](targets.json). The source links below point to the exact definitions.

| Clone folder | Definition | Expected location |
| --- | --- | --- |
| `repowalk` | `go` | [crates/gui/src/atlas/mod.rs · 89](https://github.com/hassanraza-ai/repowalk/blob/487ebd13cb11d68a7f53ea58dc403836a284a80b/crates/gui/src/atlas/mod.rs#L89) |
| `flask` | `get_flashed_messages` | [src/flask/helpers.py · 352](https://github.com/pallets/flask/blob/2c1b30d0503cfb064f1cb252e6614a06915a362a/src/flask/helpers.py#L352) |
| `express` | `andRestrictToSelf` | [examples/route-middleware/index.js · 36](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/examples/route-middleware/index.js#L36) |
| `fastapi` | `read_items` | [docs_src/dependencies/tutorial001.py · 15](https://github.com/fastapi/fastapi/blob/628c34e0cae200564d191c95d7edea78c88c4b5e/docs_src/dependencies/tutorial001.py#L15) |
| `ripgrep` | `main` | [crates/core/main.rs · 43](https://github.com/BurntSushi/ripgrep/blob/4649aa9700619f94cf9c66876e9549d83420e16c/crates/core/main.rs#L43) |
| `django` | `get_response` | [django/core/handlers/base.py · 136](https://github.com/django/django/blob/373cb3037fe4e67adbac9ac43340391e859aa957/django/core/handlers/base.py#L136) |
| `react` | `useState` | [packages/react/src/ReactHooks.js · 80](https://github.com/react/react/blob/f1338f8080abd1386454a10bbf93d67bfe37ce85/packages/react/src/ReactHooks.js#L80) |
| `next.js` | `handler` | [examples/api-routes/pages/api/people/index.ts · 5](https://github.com/vercel/next.js/blob/774563f2b994ae9686b8ec68b506a6ef3d7c9756/examples/api-routes/pages/api/people/index.ts#L5) |
| `excalidraw` | `handleCanvasPointerDown` | [src/components/App.tsx · 4593](https://github.com/excalidraw/excalidraw/blob/0dbd2a39319d41fda37b2945dea0dcbd58d6a564/src/components/App.tsx#L4593) |
| `prometheus` | `Run` | [web/web.go · 585](https://github.com/prometheus/prometheus/blob/4c35b9250afefede41c5f5acd76191f90f625898/web/web.go#L585) |

## Synthetic scale probes

Run `python3 -B benchmarks/field/scale.py --cli target/release/repowalk` after building the CLI. For a quick run append `--lines 10000`. The full run creates and discards four temporary Python trees in sequence. Sizes are 10,000, 100,000, 1 million and 5 million physical lines, including blank lines. Each file has 50 pairs of functions in 1,000 lines. Generated modules are never executed.

Each JSON line records one cold index and five distinct probes spread across the tree. Each probe searches for a unique function and looks up references by definition location. A resolved call must land at the labeled source line. An unexpected resolved location counts as incorrect, even if the right one also appears. Name-only matches and missing calls remain separate. A pass requires complete file counts, a top-20 hit and resolved references for all five probes. Check raw counts for partial indexing and inspect errors separately.

These are regular, same-file calls. They measure process startup and index loading along with navigation. They do not predict cross-module accuracy, GUI frame time or performance on mixed-language monorepos.

Run `python3 -B benchmarks/field/test_scale.py` to verify generator anchors and reference scoring. Use `--progress-json` with `run.py` to preserve completed rows on stderr if the field run is interrupted.

## Measurements

[Bounded search at afff7c96](results/afff7c96/README.md) preserved all ten ranks and all five synthetic result lists. The same-runner comparison includes raw distributions for both releases and a small increase for the file-scoped median.

[All ten unqualified queries passed at d7599860](results/d7599860/README.md), including FastAPI at rank 8 and Prometheus at rank 16. The report also covers all four source sizes and five resident-index search distributions. Reproduce the latter with `cargo run --locked --release -p repowalk-core --example search_latency`.

[Revision 8 measurements](results/8936418e/README.md) completed all ten indexes under the original settings. Next.js passed under the 10 GiB virtual memory cap. Eight projects passed the search checks. FastAPI and Prometheus still missed the top 20. Cache sizes count regular files in `.repowalk` after cold learn.

[Diagnostic rerun at 5d2d4d8c](results/5d2d4d8c/README.md) recorded seven passes, two ranking misses and a Next.js allocation failure. After a top-20 miss, the runner makes one independent search capped at 10,000 hits. Its rank and hit count stay outside the scored timings. Failed commands report elapsed time, peak RSS and exit or signal details without printing raw stderr.

[Hosted measurements at 0b44fe4f](results/0b44fe4f/README.md) cover all four synthetic sizes and nine of ten real projects. Next.js failed during indexing. The report separates search misses from unavailable results. These measurements do not cover GUI frames, editor latency, human studies or newer versions of the pinned projects.
