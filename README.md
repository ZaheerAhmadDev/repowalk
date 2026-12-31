# ![RepoWalk](docs/assets/readme/repowalk.svg)

**[Download](#downloads)** · [Flask video](https://hassanraza-ai.github.io/repowalk/tutorial.html) · [Build from source](#try-deep-read) · [CLI](#try-the-cli) · [Benchmarks](#how-fast-can-i-move-around) · [Kanban](#project-board)

**36,000 lines of Flask. Where do you start?** Pick a file on the map, follow a call to the line that matters and check whether a test took that path.

RepoWalk maps **Rust, Python, JavaScript, TypeScript and Go** projects on your machine. The desktop app and CLI work offline. For an optional explanation, review the prompt before sending it to a [local model or hosted API](REFERENCE.md#optional-explanations).

[![Flask in RepoWalk. The dependency map puts app.py in the center, with callers on the left and dependencies on the right.](docs/deep-read/flask/atlas.webp)](docs/deep-read/flask/atlas.webp)

**Flask 3.1.2**  ·  **229** files  ·  **35,973** lines  ·  **1,575** symbols  ·  **4** entry points

## One message, two reads

Flask removes a notification from the session. So why can a second call still read it?

```python
# Inside one Flask request
flash("Saved")
get_flashed_messages()  # ['Saved']
"_flashes" in session   # False
get_flashed_messages()  # ['Saved'] again
```

Open [helpers.py at line 385](https://github.com/pallets/flask/blob/3.1.2/src/flask/helpers.py#L383-L392) in **Code**. The blue line removes the messages. The green line above it decides whether that code runs.

[![Deep Read highlights session.pop on line 385 and the enclosing if flashes is None condition.](docs/deep-read/flask/guard.webp)](docs/deep-read/flask/guard.webp)

| **1 · Follow the value** | **2 · Try the second call** |
| --- | --- |
| [![Values highlights the assignments and uses of flashes.](docs/deep-read/flask/values.webp)](docs/deep-read/flask/values.webp) | [![What if shows the path with the first condition set to false.](docs/deep-read/flask/second.webp)](docs/deep-read/flask/second.webp) |
| Select `flashes` and open **Values**. Line 386 stores the list on the request. | In **What if**, set `flashes is None` to **False**. The path skips the session read. |

![Call 1 pops the list from the session and caches it on the request. Call 2 reads that cache. Both return Saved.](docs/assets/readme/flask.svg)

**The session key is gone. The request still has a copy.** What if shows a possible path. Running the Python example in Flask 3.1.2 confirmed the result.

[Watch the investigation in English →](https://hassanraza-ai.github.io/repowalk/tutorial.html)

## Pick your next question

| **Where should I start?** | **Who calls this function?** |
| --- | --- |
| [![Flask Overview suggests an entry point and lists components by size.](docs/deep-read/flask/overview.webp)](docs/deep-read/flask/overview.webp) | [![Inspector expands ensure_sync while retaining the earlier callers on the map.](docs/deep-read/flask/follow.webp)](docs/deep-read/flask/follow.webp) |
| **Overview** suggests a first file. Use [Atlas](REFERENCE.md#explore-in-atlas) to follow its dependencies. | **Inspector** [keeps earlier branches in place](docs/spatial-map.md) as you expand the next caller. |
| **Which code deserves a closer look?** | **Did my test reach this line?** |
| [![Flask Health ranks functions by complexity.](docs/deep-read/flask/health.webp)](docs/deep-read/flask/health.webp) | [![The checkout lab shows line hits and misses beside the call map.](site/media/before.webp)](site/media/before.webp) |
| **Health** flags complex functions and cycles. [Check test priorities](docs/understand-verify/REVIEW.md#test-priorities) before a refactor. | **Run** shows recorded hits. In the [checkout lab](docs/checkout-lab.md), a second test raises coverage from **9 to 11 of 12** statements. |

## What's new in the source build

Build from `main` for these workflows. [Preview 6](#downloads) is an earlier snapshot.

- **Trace a request.** Start with a route in [Feature Explorer](docs/understand-verify/FEATURES.md). Follow callbacks and spot unresolved steps or a mismatched HTTP method.
- **Check an AI-generated patch.** Put the original request beside the diff in [Review](docs/understand-verify/REVIEW.md). Inspect changed dependencies, affected callers and LCOV hits on added lines.
- **Follow the data.** Compare inputs and guards in [Values](docs/understand-verify/SLICES.md), or follow a [SQL foreign key](docs/understand-verify/FEATURES.md#inspect-a-sql-schema) back to its declaration.
- **Share your route through the code.** Save stops in [Notebook](docs/understand-verify/MEMORY.md), check for stale files and send a teammate the ordered locations without your notes or source text.

> **Shortcut** · Press **Ctrl+K** to search commands, files and symbols. Type `here:` to search just the open file. [Search guide](docs/understand-verify/SEARCH.md)

## Downloads

**[RepoWalk 2.1 Preview 6](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.6)** includes the desktop app, CLI and a sample project. Extract the whole archive, launch the app and open the included `sample` folder.

| Download | Open after extraction | Verify |
| --- | --- | --- |
| [Linux · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz) | `RepoWalk Desktop` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz.sha256) |
| [Windows · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip) | `RepoWalk Desktop.exe` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip.sha256) |
| [macOS 12+ · Apple silicon and Intel](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz) | `RepoWalk.app` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz.sha256) |

Windows may show an unknown publisher warning. The Mac app is ad hoc signed without Apple notarization.

## Try Deep Read

**Follow a click through RepoWalk’s own code.** With [Rust 1.96 or newer](https://rustup.rs/) and a graphical desktop, open the line that moves the Atlas map.

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo run --locked --release -p repowalk-gui -- . --code crates/gui/src/atlas/mod.rs:93
```

[![RepoWalk reading its own Rust navigation code with the call to spatial.follow selected.](docs/deep-read/reader.png)](docs/deep-read/reader.png)

Select `id` in [`self.spatial.follow(*old, id, view)`](crates/gui/src/atlas/mod.rs#L93). Choose **Follow argument**. It becomes `to` in [`Map::follow`](crates/gui/src/atlas/spatial.rs#L34), then `next` in `Map::link`. Hit **Back** to return to your selection.

[Deep Read walkthrough](docs/deep-read/README.md) · [Reading trails](docs/deep-read/README.md#read-a-long-file) · [Language support](docs/deep-read/README.md#language-coverage-and-privacy)

## Try the CLI

From the checkout root, find a function in the sample and inspect its callers.

```sh
cargo build --locked -p repowalk-cli
./target/debug/repowalk find b_fn fixtures/sample --file b.rs --limit 1 --json
./target/debug/repowalk refs b.rs:6 fixtures/sample --json
```

The definition is at [`b.rs:6`](fixtures/sample/b.rs#L6). The second command lists [`b::b_fn()` at `a.rs:7`](fixtures/sample/a.rs#L7) under `by_name`. That means the name matched, but RepoWalk couldn't prove the connection. Open the line to check it yourself.

[CLI reference](REFERENCE.md#cli-examples) · [Docker](REFERENCE.md#cli-for-docker) · [VS Code](editors/vscode/README.md) · [Read-only MCP server](integrations/mcp/README.md)

## How fast can I move around?

**10 real projects · 200 searches · 200 top-20 hits.** The [full-project benchmark](docs/understand-verify/FIELD-RESULTS.md#twenty-repeats-under-4-gib) repeated one hand-checked question per repository 20 times under a 4 GiB per-process limit. The expected definition held the same rank on every repeat.

[![Desktop timing chart. At five million lines the median file open was 30.18 ms, line jumps took 4.17 ms at p95 and previews took 25.25 ms at p95. Open the benchmark for the full data.](docs/assets/readme/scale.svg)](docs/understand-verify/DESKTOP-SCALE.md#file-list-changes-at-0faae70)

The [desktop test](docs/understand-verify/DESKTOP-SCALE.md) used generated Python projects on headless Linux. At each size it opened **5 files**, jumped to **100 lines** and checked **100 definition previews**. On the five-million-line project, **95 of 100 jumps took 4.17 ms or less**. That’s what p95 means.

These timings start after indexing and exclude startup and GPU rendering. On the largest project, one file took **206 ms** to open. [See repeat runs and limits](docs/understand-verify/DESKTOP-SCALE.md#repeat-the-slowest-opening-case).

## Project board

[![Kanban at the roadmap merge. 184 tasks done, none waiting, active or blocked. The tasks span implementation, testing, maintenance, release, design and requirements.](docs/assets/readme/board.svg)](docs/project-board.md)

All **184 cards** were marked done in the [board snapshot at the roadmap merge](https://github.com/hassanraza-ai/repowalk/tree/9a198d3032daf3dfcf238eef70650ea8d03fc734/board/tasks). The [roadmap ledger](docs/understand-verify/STATUS.md) tracks developer trials, usability findings and maintainer agreement separately.

[Project board](docs/project-board.md) · [Architecture](docs/architecture.md) · [Contributing](REFERENCE.md#contributing) · [Full reference](REFERENCE.md) · [Website](https://hassanraza-ai.github.io/repowalk/) · [Launch film](https://hassanraza-ai.github.io/repowalk/#launch)

Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk) · [Apache-2.0](LICENSE)
