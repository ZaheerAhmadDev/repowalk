# RepoWalk codebase reading guide

Baseline: fork main at 791cc47 · 2026-12-06

The [source map](codebase-map.md) indexes declaration ranges in every tracked
first-party Rust source, test, and example file. Use the paths below to follow a
feature through the program. The line index is generated from syntax and
provides navigation. The execution paths and findings below are the areas
reviewed by hand.

## Runtime paths

| Path | Where to read | What passes between modules |
| --- | --- | --- |
| Command dispatch | [CLI main](../crates/cli/src/main.rs), [commands](../crates/cli/src/commands/mod.rs) | Clap arguments select an index-only command or a command that learns a repository. Text and JSON renderers consume the resulting data. |
| Indexing | [walk](../crates/core/src/walk.rs), [pipeline](../crates/core/src/pipeline.rs), [resolve](../crates/core/src/resolve.rs), [store](../crates/core/src/store.rs) | An ignored-path-aware file list drives parallel extraction. Resolution turns call sites and imports into edges with confidence. The store writes the frozen index and file stamps. |
| Learning | [learn](../crates/core/src/learn.rs), [analyze](../crates/core/src/analyze/mod.rs), [analysis](../crates/core/src/analysis.rs), [CLI artifact loading](../crates/cli/src/commands/artifacts.rs) | The learn driver reuses the index pipeline and analyzes changed files. It returns the index and analysis together, with phase updates for the GUI. The analysis-backed CLI queries use that pair. |
| Search and references | [core search](../crates/core/src/search.rs), [core references](../crates/core/src/refs.rs), [GUI search](../crates/gui/src/sidebar/search.rs), [GUI references](../crates/gui/src/usage/refs.rs) | Search ranks paths and symbol IDs. References resolve use sites by declaration and label name-only matches separately. The GUI uses the selected ID to show references and open the source site. |
| GUI opening and views | [App](../crates/gui/src/app.rs), [repository open](../crates/gui/src/repository_open.rs), [tabs](../crates/gui/src/tabs.rs), [reading view](../crates/gui/src/read.rs) | App adopts a successful destination from the worker, updates active workspace state, and uses the selected file or symbol across views. [ADR 0001](adr/0001-gui-repository-open.md) records the open lifecycle. |
| Graph and flow | [graph state](../crates/gui/src/graph/filter.rs), [graph rendering](../crates/gui/src/graph/render.rs), [graph interaction](../crates/gui/src/graph/interaction.rs), [core flow](../crates/core/src/flow.rs) | Graph turns index edges into display nodes and applies folder filters before drawing. The canvas maps selection and camera state to pixels. Core flow walks call adjacency for traces and waves. |
| Verification | [CLI end-to-end](../crates/cli/tests/cli_e2e.rs), [core tests](../crates/core/tests), [headless GUI probes](../crates/gui/src/shell_probe.rs) | CLI tests execute the binary, core tests exercise real fixtures and cache invalidation, and GUI probes drive controls and inspect state or rendered shapes. |

## Changes from this review

- Added **repowalk learn PATH** to build or refresh both caches and print
  file, symbol, and analysis counts. A repository with no extracted entities
  can still be learned. Analysis-backed queries describe the empty result
  accurately. The previous error suggested **repowalk map**, which only builds
  the index and could not remedy an empty analysis.
- Added **repowalk find QUERY PATH --limit N** for scripts and large result sets.
  Text and JSON share the limited ranked result set. The default is 20, and zero
  requests an empty result set.
- Fixed fuzzy comparison for non-ASCII upper and lower case in file paths and
  symbols while preserving the original spelling in results and existing
  camel-case ranking signals.

- Removed a warm-index panic when a cache file disappears between validation
  and the second read. The pipeline now keeps the validated in-memory index.
  A regression deletes the cache during the warm progress callback.

## Findings still open

1. **Cache writers can interfere.** The [index store](../crates/core/src/store.rs)
   uses fixed temporary names and publishes the index and stamp header with
   separate renames. The [learn driver](../crates/core/src/learn.rs) similarly
   publishes analysis and stamps separately. A cancelled GUI worker can still
   be writing when a new worker or CLI invocation opens the same repo. A
   deterministic concurrent-writer fixture should establish the failure modes
   before changing the cache format or locking policy.
2. **Name-only calls are hard to find from Search.** The resolved-call shortcut
   can open an empty References panel even when name-only calls exist. The
   confidence filter can reveal them today. An explicit recovery action would
   preserve the distinction while shortening the path to those candidates.
