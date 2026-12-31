# RepoWalk

**Explore a codebase, trace a call and check what changed.**

RepoWalk is a local-first desktop app and CLI for Rust, Python, JavaScript, TypeScript and Go. Start with a dependency map, jump to the source and compare a change against the original request. Search, navigation and static analysis work offline. Model-assisted explanations are optional.

[Download Preview 6](#downloads) · [Build from source](#try-deep-read) · [What’s new](#whats-new-in-the-source-build) · [Project board](docs/project-board.md) · [Watch the tour](https://hassanraza-ai.github.io/repowalk/tutorial.html)

[![The Flask dependency map with app.py between its callers and dependencies](docs/deep-read/flask/atlas.webp)](docs/deep-read/flask/atlas.webp)

*Flask 3.1.2, opened locally in RepoWalk*

| Files | Lines | Symbols | Entry points |
| :---: | :---: | :---: | :---: |
| **229** | **35,973** | **1,575** | **4** |

## What's new in the source build

Build from `main` for the latest tools. The [Preview 6 downloads](#downloads) are an earlier snapshot with Deep Read and Review.

| Question | Where to start |
| --- | --- |
| Which handler receives this request? | In [Feature Explorer](docs/understand-verify/FEATURES.md), follow a request through a route and its callbacks. Check method mismatches and unresolved steps before trusting the path. |
| Where did this value come from? | Select an identifier in **Code** and open [Values](docs/understand-verify/SLICES.md). Compare inputs, uses and guards, then follow an argument into another function. |
| Did this patch meet the request? | In [Review](docs/understand-verify/REVIEW.md), compare revisions or import a local PR file. Check prompt clauses, changed dependencies, affected callers and recorded LCOV hits. |
| How are these tables connected? | Open a [SQL schema](docs/understand-verify/FEATURES.md#inspect-a-sql-schema) and follow a foreign key to the referenced columns and source line. |
| How can a teammate retrace my investigation? | Save stops in [Notebook](docs/understand-verify/MEMORY.md), check for changed files and share ordered locations without including notes or source text. |

**Keyboard tip.** Press **Ctrl+K** for commands, files and symbols. Type `here:` to narrow the search to the open file. Press **Enter** to open a result. [Search guide](docs/understand-verify/SEARCH.md)

## One message, two reads

Imagine a Flask app shows the same notification twice. You find a `pop` in the code. Shouldn't that remove it?

We tried this inside one Flask request.

```python
flash("Saved")
get_flashed_messages()  # ['Saved']
"_flashes" in session   # False
get_flashed_messages()  # ['Saved'] again!
```

**Find the catch.** Open [helpers.py at line 385](https://github.com/pallets/flask/blob/3.1.2/src/flask/helpers.py#L383-L392) in **Code**. The blue line removes the messages. The green line decides whether it runs.

[![Deep Read highlights session.pop and the enclosing if flashes is None check](docs/deep-read/flask/guard.webp)](docs/deep-read/flask/guard.webp)

| Follow the value | Try the second call |
| --- | --- |
| [![Values highlights the assignments and uses of flashes](docs/deep-read/flask/values.webp)](docs/deep-read/flask/values.webp) | [![What if with the first condition set to false](docs/deep-read/flask/second.webp)](docs/deep-read/flask/second.webp) |
| Select **Values**. Line 386 saves the list on the request. Line 383 reads it back. | In **What if**, set `flashes is None` to **False**. The session read drops out of the path. |

```mermaid
flowchart LR
    A{"Messages already cached<br/>on this request?"} -->|First call · No| B["Pop from session"]
    B --> C["Cache on request"]
    C --> D["Return Saved"]
    A -->|Second call · Yes| D
    style A fill:#172d48,stroke:#73bcff,color:#fff
    style D fill:#103b34,stroke:#39d6ac,color:#fff
```

**The session key is gone, but the request still has a copy.** What if shows a possible path. We ran the Python example separately to check the result. [Watch the full Flask investigation →](https://hassanraza-ai.github.io/repowalk/tutorial.html)

## Try Deep Read

Open RepoWalk’s own navigation code. You’ll need [Rust 1.96 or newer](https://rustup.rs/) and a graphical desktop. For a terminal-only example, [try the CLI](#try-the-cli).

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo run --locked --release -p repowalk-gui -- . --code crates/gui/src/atlas/mod.rs:93
```

[![RepoWalk reading its own Atlas navigation code with three enclosing guards](docs/deep-read/reader.png)](docs/deep-read/README.md)

**Which `follow` gets called?** Select `id` in `self.spatial.follow(*old, id, view)`. Choose **Follow argument**. The destination becomes `to` in `Map::follow`, then `next` in `Map::link`. Hit **Back** to return to your selection.

[Step-by-step walkthrough](docs/deep-read/README.md) · [Reading trails and shortcuts](docs/deep-read/README.md#read-a-long-file) · [Language support](docs/deep-read/README.md#language-coverage-and-privacy)

## Try the CLI

From the checkout root, find a declaration in the included sample and inspect its callers.

```sh
cargo build --locked -p repowalk-cli
./target/debug/repowalk find b_fn fixtures/sample --file b.rs --limit 1 --json
./target/debug/repowalk refs b.rs:6 fixtures/sample --json
```

The definition is at `b.rs:6`. The second command reports `b::b_fn()` at `a.rs:7` under `by_name`. RepoWalk found a candidate call site but could not prove the link. Open that line before relying on it.

[CLI reference](REFERENCE.md#cli-examples) · [Docker](REFERENCE.md#cli-for-docker) · [VS Code extension](editors/vscode/README.md) · [Read-only MCP server](integrations/mcp/README.md)

## Pick your next question

| Where do I start? | Who calls this? |
| --- | --- |
| [![Flask overview with suggested entry points and component sizes](docs/deep-read/flask/overview.webp)](docs/deep-read/flask/overview.webp) | [![Inspector expands ensure_sync while retaining app.py and the earlier callers](docs/deep-read/flask/follow.webp)](docs/deep-read/flask/follow.webp) |
| **Overview** suggests an entry point and shows where the code lives. | **Inspector** keeps earlier branches visible as you [follow callers](docs/spatial-map.md). |
| **What deserves a closer look?** | **Did the test hit my change?** |
| [![Flask health report ranks functions by complexity](docs/deep-read/flask/health.webp)](docs/deep-read/flask/health.webp) | [![Imported coverage for the checkout example](docs/assets/review/lcov.png)](docs/checkout-lab.md) |
| **Health** flags complex functions, dependency cycles and uncertain links. | **Run** pairs imported coverage with source. [Try the checkout lab](docs/checkout-lab.md). |

## How fast can I move around?

The [full-project benchmark](docs/understand-verify/FIELD-RESULTS.md#twenty-repeats-under-4-gib) indexed ten pinned repositories under a 4 GiB per-process limit. All 200 searches returned the expected definition in the first 20 results at a consistent rank. Each project had one hand-checked question, repeated 20 times.

In a separate [desktop benchmark](docs/understand-verify/DESKTOP-SCALE.md), the optimized Code view opened five files per project and checked 100 jumps and 100 definition previews at each size.

| Generated Python source | Median file open | Warm line jump p95 | Definition preview p95 |
| --- | ---: | ---: | ---: |
| 10,000 lines | 7.78 ms | 4.58 ms | 4.72 ms |
| 100,000 lines | 6.83 ms | 2.79 ms | 1.76 ms |
| 1 million lines | 7.83 ms | 2.56 ms | 3.29 ms |
| 5 million lines | 30.18 ms | 4.17 ms | 25.25 ms |

These headless Linux measurements use an existing index at [0faae70](https://github.com/hassanraza-ai/repowalk/commit/0faae70286a567ae0ddca4aed3fd961ff01ac52e). Startup and GPU presentation are excluded. Individual opens varied, with one taking 206 ms on the largest fixture.

## Downloads

**[Preview 6](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.6)** bundles the desktop app, CLI and sample project. Try **Code → Values** to trace a local variable, or **Review** to compare a patch against its prompt.

| Download | Open after extraction | Verify |
| --- | --- | --- |
| [Linux · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz) | `RepoWalk Desktop` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz.sha256) |
| [Windows · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip) | `RepoWalk Desktop.exe` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip.sha256) |
| [macOS 12+ · Apple silicon and Intel](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz) | `RepoWalk.app` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz.sha256) |

Extract the whole archive and open the included `sample` folder. Windows may show an unknown publisher warning. The Mac app is ad hoc signed without Apple notarization.

## Project and development

Follow the [project board](docs/project-board.md) and [roadmap evidence](docs/understand-verify/STATUS.md) for completed work, open performance questions and user testing. See the [architecture guide](docs/architecture.md) and [contribution guide](REFERENCE.md#contributing) to get started.

[Website](https://hassanraza-ai.github.io/repowalk/) · [Launch film](https://hassanraza-ai.github.io/repowalk/#launch) · [Full reference](REFERENCE.md) · [Apache-2.0](LICENSE)

Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk).
