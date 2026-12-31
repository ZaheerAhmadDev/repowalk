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
