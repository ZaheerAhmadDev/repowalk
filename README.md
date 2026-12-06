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

Or install the terminal command with `cargo install --path crates/cli`. Run `repowalk --help` for `report`, `explain`, `flow`, `refs`, `variables`, and `complexity`. The `report` command exits nonzero for configured error-level guardrail findings.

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

See the [architecture map](docs/architecture.md) and [v3 design plan](docs/v3-plan.md). Open an issue before a large change.

## License

[Apache-2.0](LICENSE). This is Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk).
