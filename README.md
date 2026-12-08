# RepoWalk

![RepoWalk. Open a repository, find a starting point, and follow the code.](docs/assets/repowalk-workflow.svg)

**A local-first desktop explorer for unfamiliar codebases.** Start with a suggested reading tour, inspect the source behind a symbol, then trace its callers and dependencies. No AI service, account, or API key is required.

[Try the bundled example](#quick-start) · [Explore the workflow](#a-first-walkthrough) · [Architecture and internals](docs/architecture.md) · [Upstream project](https://github.com/ZaheerAhmadDev/repowalk)

## Quick start

Build this fork from source with [Rust 1.95 or newer](https://rustup.rs/). The GUI needs a graphical desktop session. The CLI examples below do not open a window.

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo run --release -p repowalk-gui -- ./fixtures/sample
```

Use `.` to explore RepoWalk itself, pass a different directory, or open one from the app. The first build downloads Rust dependencies; the analysis itself runs locally.

## A first walkthrough

| Start with a question | Try this |
| --- | --- |
| Where do I begin? | Open **Repo 101**, then use **Tour** to get a reading order with a reason for each stop. |
| What does this function do? | Search for the symbol, open its source, then use **Read** to connect the file outline, references, and diagrams. |
| Who actually calls it? | Select the symbol and choose **Show resolved call sites**. Open a caller directly at the indexed line. |
| How does it fit into the system? | Choose **Focus in Graph** to locate the symbol. Drill into a folder in the Layered layout and use breadcrumbs to return. |
| What can I share? | Export diagrams to Mermaid, Graphviz DOT, or SVG, or generate an architecture report from the CLI. |

**Try it in the sample:** search for `step_one` and choose **Show resolved call sites**. Open the caller `run` at [tool.py:6](fixtures/sample/tool.py#L6). Then return to the selected symbol and choose **Focus in Graph**. The sample’s [reference index](fixtures/golden/index.json) marks this call as exact.

Rust, Python, TypeScript, JavaScript, and Go are supported. RepoWalk uses static analysis: exact, name-only, ambiguous, and unresolved edges are distinguished. Dynamic behavior and incomplete references still need to be checked against the source.

## CLI examples

Run these from this checkout. Replace `./fixtures/sample` with the directory you want to explore.

```sh
cargo run --release -p repowalk-cli -- map ./fixtures/sample
cargo run --release -p repowalk-cli -- tour ./fixtures/sample
cargo run --release -p repowalk-cli -- find "step_one" ./fixtures/sample --json
cargo run --release -p repowalk-cli -- graph --format mermaid --scope call ./fixtures/sample
```

---

## Usage

### GUI

```bash
repowalk-gui ./some-repo      # launch the GUI on a repo
```

You can also pick a folder from inside the app.

### CLI

A small terminal twin of the GUI — the same core, the same numbers:

```bash
# orientation
repowalk map ./repo                  # metrics, tree, and health in one screen
repowalk tour ./repo                 # numbered reading order with why-lines
repowalk explain build_index ./repo  # signature, docs, callers, callees
repowalk find "index json" ./repo    # ranked fuzzy hits: path:line  name  score
repowalk find "index json" ./repo --json   # the same ranked hits as JSON
repowalk flow A B ./repo             # A→B trace with hop confidence (--from S --depth N, --md)

# the v2 surface (--json where noted, for scripts)
repowalk report ./repo               # the architecture report, Markdown (--json for the data)
repowalk graph --format mermaid --scope call ./repo     # mermaid | dot | svg | png
repowalk graph --format dot --scope cfg --symbol f ./repo
repowalk variables src/main.rs ./repo --json
repowalk complexity --by function --top 20 ./repo --json
repowalk refs index.json ./repo --json
```

`report` also runs the guardrails in `rules.json` and **exits non-zero** when a rule at `Error` severity fires, so it drops straight into CI.

Or install the terminal command with `cargo install --path crates/cli`. Run `repowalk --help` for `report`, `explain`, `flow`, `refs`, `variables`, and `complexity`.

### Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Ctrl+P` | Quick Open a file |
| `Ctrl+K` | Open the command palette |
| `/` | Focus Search |
| `j` / `k`, then `Enter` | Navigate and open a result |
| `Ctrl+E` | Show the reading view |
| `?` | Show the shortcuts overlay |

## How it works

The shared Rust core walks a repository, extracts definitions and references with tree-sitter, resolves what it can, and builds the data used by both the desktop and terminal interfaces. Analyses are cached under `.repowalk/` in the inspected directory. Notes also live there.

| Area | Role |
| --- | --- |
| [Core](crates/core) | Parsing, indexing, relationships, metrics, and exporters |
| [Desktop GUI](crates/gui) | Guided reading, navigation, graphs, and editor |
| [CLI](crates/cli) | Scriptable views over the same index |
| [Sample](fixtures/sample) | Small Rust and Python project used in the walkthrough |
| [Fixtures](fixtures) | Other regression inputs for contributors |

## Development

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

---

## Roadmap

Shipped in 2.0: TypeScript / JavaScript, SVG graph export, control-flow / types / modules diagrams, usage and reference panels, notes, light theme, repo 101, a force ⇄ layered graph layout toggle, and CI guardrails.

Shipped since 2.0: **U1 session persistence** — a relaunch reopens the last repository, its tabs, the chosen theme and the graph layout; the Open dialog lists recent repositories; a comfortable/compact density toggle lives in the View menu. **U2 reading view** — `Ctrl+E` (or the **Read** segment) stitches a file's symbols, reading order, selected-symbol callers/callees, usage split and diagram/flow jumps into one page.

**U3 Search and U4 graph navigation** — use **Regex (.*)** in Search for symbol names and file paths, or the `.*` toggle in `Ctrl+P` for file paths. Right-click a symbol result to find its call sites, split into resolved and name-only matches. Double-click a result to center it in Graph. In the layered layout, click a collapsed module to zoom into it, then use the breadcrumbs to go back. **Browse folders** also works without collapsed modules.

Remaining work in the [v3 plan](docs/v3-plan.md) includes font scaling, richer syntax highlighting, and caller markers.

Deliberately **not** planned — these would make repowalk something it is not:
- AI/LLM summaries (the whole point is ground truth you can verify yourself)
- Refactoring / editing automation (repowalk tells you what the code is, not what it should be)
- Git churn, diff and watch modes (the analysis is keyed to a checkout, not to history)
- A Tauri / web port (a desktop app that never touches the network)

---

## Contributing

Contributions are welcome. Look for small, labeled issues to get started, and open an issue before large changes. Please run `cargo test` and `cargo clippy -- -D warnings` before opening a PR. See also the [architecture map](docs/architecture.md) and [v3 design plan](docs/v3-plan.md).

## License

[Apache-2.0](LICENSE). This is Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk).
