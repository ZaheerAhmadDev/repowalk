# Find a particular declaration

Use **Ctrl+K** for fuzzy matches across symbols and paths. If several definitions have the same name, open the relevant file and type `here: read_items` in the palette. The file filter applies before the result limit. The Search sidebar keeps its own query and regex settings.

Whole-name matches receive two additional points. Documentation and path matches still contribute half a point each. An exact symbol can now outrank an otherwise equivalent prefix even if the longer name has both bonuses. Equal scores retain the target-ID ordering.

## Check the pinned lookups

These are separate correctness checks using the [field targets](../../benchmarks/field/targets.json). They do not replace any baseline measurement.

| Project and query | Original result | After the whole-name bonus |
| --- | --- | --- |
| RepoWalk `go` | `crates/gui/src/atlas/mod.rs:89` ranked 25 of 395, below longer names including `golden_rust_cfg`. | Rank 2. Both exact matches appear at the top. |
| FastAPI `read_items` | `docs_src/dependencies/tutorial001.py:15` ranked 32 of 289. | Rank 31, still outside the first 20. The index contains 272 exact matches. |

The original binary used the source at [038e7e0](https://github.com/hassanraza-ai/repowalk/commit/038e7e01ff005d02892bfcb1296cdbb3b7f72b04). The comparison used the [ranking change](https://github.com/hassanraza-ai/repowalk/commit/8c9a60098c16c33daff66a434627efa263f85e3e) on the same pinned trees. To inspect ranks beyond the benchmark cutoff, run `repowalk find go . --json --limit 100000` or substitute the FastAPI query in that project.

## Typed script declarations

An exported function such as `selectItem<T>(value: T)` should appear as `selectItem` in search. The index now uses the declaration name for generic functions and methods. A leading `@flow` comment in JavaScript allows a TSX parsing fallback when the normal parse contains errors and the fallback recovers more complete top-level functions. This covers a shared subset of the two syntaxes. It does not resolve all Flow syntax or run a type checker.

The new internal cache versions trigger fresh indexing and analysis when an older cache is encountered. Source locations and the public index format are unchanged.

On the pinned **whole React project**, the expected declaration at `packages/react/src/ReactHooks.js:80` was absent before the [script fix](https://github.com/hassanraza-ai/repowalk/commit/aea3ef3b0fec07f3d36900f3900e7e39182c9a70). The debug CLI then ranked it fourth of 189. Four definitions scored equally. A separate check on the isolated file reopened an old cache and returned the declaration at line 80.

## Narrow CLI results to one file

When you know the file but many files define the same symbol, use the exact repository-relative path from the index. Run this example from the pinned FastAPI tree.

```sh
repowalk find read_items . --file docs_src/dependencies/tutorial001.py --limit 1 --json
```

The scoped lookup returned `docs_src/dependencies/tutorial001.py:15` first. The option limits candidates to symbols in that file before ranking. A missing indexed path produces an error. A known file with no matching symbols returns no hits. Omit `--file` to include file paths and symbols across the repository. A scoped success does not count as a pass for the original unscoped question.

## Whole-project lookup before directory ranking

A fresh release CLI with the bounded script previews and file filter searched each full [pinned tree](../../benchmarks/field/targets.json). For each project, run `repowalk find SYMBOL ROOT --limit 20 --json`. If the target is missing, inspect its rank separately with `--limit 100000`. Then add `--file PATH --limit 1` to the original query in place of `--limit 20`. Each scoped result matched the expected ID, file and line.

| Project | Query | Unscoped rank | File-scoped rank |
| --- | --- | ---: | ---: |
| repowalk | `go` | 2 | 1 |
| flask | `get_flashed_messages` | 1 | 1 |
| express | `andRestrictToSelf` | 1 | 1 |
| fastapi | `read_items` | 31 | 1 |
| ripgrep | `main` | 1 | 1 |
| django | `get_response` | 2 | 1 |
| react | `useState` | 4 | 1 |
| next.js | `handler` | 7 | 1 |
| excalidraw | `handleCanvasPointerDown` | 1 | 1 |
| prometheus | `Run` | 43 | 1 |

Eight of ten original targets appeared in the first 20. FastAPI and Prometheus needed the expanded query to locate them. This was one search check per pinned tree, with a 3.5 GiB per-process address-space limit. It opens an index through `find` and does not establish that a full `learn` can complete within that limit. The release binary had SHA-256 `0e42abb1fd293df8116f0e5199f0583b5248d14fa248e03ae2f63d00ba92382f`.

## Directory ranking

Unscoped search gives a quarter point to the highest-scoring declaration in each direct parent directory whose name matches the query verbatim. Equal scores favor the earlier target ID. This happens before truncation. The bonus depends on case, while ordinary matching remains case-insensitive. Other declarations still compete for places. File-scoped queries skip the bonus.

With the original questions, limits and expected locations unchanged, the [revision 9 field check](FIELD-RESULTS.md#revision-9-under-4-gib) moved FastAPI from rank 31 to 8 and Prometheus from 43 to 16. All ten unscoped targets stayed in the first 20 on each of three repetitions. No project-specific rule or file filter was used.

## Bounded search verification

Run `cargo run --locked --release -p repowalk-core --example search_latency` at each revision. The example generates 500,000 symbols in 5,000 files, warms each query once, then measures 21 calls with a limit of 20. The file scope is `src/group_099/unit_4999.rs`. All five queries returned the same ordered targets, paths, lines and scores in every build. The [samples](search-samples.json) retain each shared result list once and the sorted microseconds in run order.

Each cell shows median / p95 in milliseconds, the 11th and 20th ordered observations. The first two columns compare full sorting with batching. The next three used the same 7983b28 executable. A local build ran during the first two of those runs. The last ran with the field check still active and compilation stopped. This Linux host had a four-CPU quota. Variation is substantial. The broad `normalize` query still exceeded the proposed 100 ms budget at p95 in all three runs. The example times the resident ranker alone, excluding keystrokes and painting.

| Query | Scope | Hits | 3198fcc | 60aaa87 | 7983b28 A | 7983b28 B | 7983b28 C |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `n` | all | 20 | 448.46 / 948.22 | 98.03 / 180.20 | 57.07 / 74.57 | 74.08 / 82.08 | 47.40 / 148.12 |
| `normalize` | all | 20 | 536.06 / 1236.54 | 71.92 / 232.61 | 102.25 / 212.33 | 102.30 / 142.30 | 89.59 / 216.79 |
| `normalize_4999_99` | all | 1 | 142.31 / 187.57 | 56.36 / 63.70 | 48.82 / 95.07 | 62.58 / 160.56 | 52.83 / 109.07 |
| `normalize` | file | 20 | 13.48 / 30.84 | 13.93 / 23.43 | 22.31 / 81.58 | 16.39 / 24.58 | 13.48 / 18.13 |
| `absent` | all | 0 | 146.12 / 257.25 | 57.64 / 128.34 | 57.98 / 90.72 | 37.05 / 62.78 | 35.51 / 42.48 |

The [independent regression](../../crates/core/tests/search_limits.rs) checks explicit expected hits. A better declaration arrives after 240 weaker matches and displaces the earlier directory winner. The old winner must stay eligible at its original score. The test also reverses traversal, checks a file tie and verifies scoped scoring. A second test covers accented case folding, word boundaries and adjacent matches. Run `cargo test --locked -p repowalk-core --test search_limits`.

## Reproducing the paired comparison

Run `python3 -B benchmarks/search/run.py` from the checkout with 9dc4298 in Git history. The runner uses Cargo's resolved library and macro directories, including toolchains that place each crate in its own directory. On Linux with Rust 1.101.0, the previous single-directory command failed with E0463 for both Serde and RepoWalk Core. After the fix, all nine [paired queries](../../benchmarks/search/README.md) on 250,000 symbols agreed on ordered targets, paths, lines and scores. Single timings from that script are diagnostic.

## ASCII prefix and path scoring

[6138050](https://github.com/hassanraza-ai/repowalk/commit/61380507c5d03c5dba2008684adac46128907b10) skips a second substring scan if the first subsequence consumed exactly the query length. Otherwise a later substring can still earn its bonus. Short ASCII substring checks reject a window on the first mismatched byte. An earlier experiment cached the previous path score. It improved broad queries but slowed some file-scoped searches, so it was discarded. All scoring remains local to each match.

The [samples](search-prefix.json) compare the ranker in 7983b28 with the new implementation. Both used the [resident search example](../../crates/core/examples/search_latency.rs) with the scorer compiled separately with `rustc -O` and the same model library. The comparison checked every ordered hit against the [earlier vectors](search-samples.json). Each process warmed each query once, then timed 21 calls. Four runs per implementation alternated in ABBA then BAAB order on logical CPU 2 with local builds finished. The table shows the median and 80th observation of 84 elapsed times. The first two exploratory runs overlapped builds and had substantially more timing variation.

| Query | Scope | Old median ms | Old p95 ms | New median ms | New p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| `n` | all | 52.06 | 136.46 | 43.24 | 102.53 |
| `normalize` | all | 74.62 | 213.47 | 55.65 | 131.82 |
| `normalize_4999_99` | all | 52.62 | 113.50 | 47.48 | 66.48 |
| `normalize` | file | 14.80 | 24.70 | 14.08 | 19.44 |
| `absent` | all | 36.86 | 58.68 | 35.28 | 86.71 |

All five medians were lower in this comparison. The p95 for the absent query rose from 58.68 to 86.71 ms. The two broad queries still exceeded 100 ms at p95. This measures the ranking function on one synthetic corpus. It does not establish an end-to-end response budget.
