# RepoWalk

**Start with the whole repo. Find the line that explains it.**

[Project board](docs/project-board.md) · [Try Deep Read](#try-deep-read) · [Downloads](#downloads) · [Watch the tour](https://hassanraza-ai.github.io/repowalk/tutorial.html) · [CLI & Docker](REFERENCE.md#cli-for-docker) · [Website](https://hassanraza-ai.github.io/repowalk/)

[![The Flask dependency map with app.py between its callers and dependencies](docs/deep-read/flask/atlas.webp)](docs/deep-read/flask/atlas.webp)

*Flask 3.1.2, opened locally in RepoWalk*

| Files | Lines | Symbols | Entry points |
| :---: | :---: | :---: | :---: |
| **229** | **35,973** | **1,575** | **4** |

RepoWalk is a desktop code explorer and CLI. Open a local project, pick a starting point and follow the calls into the source. The map and reader work offline. If you want a second opinion, preview the context before sending it to a local or hosted model.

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

Take RepoWalk apart with RepoWalk. Download [Preview 6](#downloads) or build from source with [Rust 1.96+](https://rustup.rs/) on a graphical desktop.

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo run --locked --release -p repowalk-gui -- . --code crates/gui/src/atlas/mod.rs:93
```

[![RepoWalk reading its own Atlas navigation code with three enclosing guards](docs/deep-read/reader.png)](docs/deep-read/README.md)

**Which `follow` gets called?** Select `id` in `self.spatial.follow(*old, id, view)`. Choose **Follow argument**. The destination becomes `to` in `Map::follow`, then `next` in `Map::link`. Hit **Back** to return to your selection.

[Step-by-step walkthrough](docs/deep-read/README.md) · [Reading trails and shortcuts](docs/deep-read/README.md#read-a-long-file) · [Language support](docs/deep-read/README.md#language-coverage-and-privacy)

## Pick your next question

| Where do I start? | Who calls this? |
| --- | --- |
| [![Flask overview with suggested entry points and component sizes](docs/deep-read/flask/overview.webp)](docs/deep-read/flask/overview.webp) | [![Inspector expands ensure_sync while retaining app.py and the earlier callers](docs/deep-read/flask/follow.webp)](docs/deep-read/flask/follow.webp) |
| **Overview** suggests an entry point and shows where the code lives. | **Inspector** keeps earlier branches visible as you [follow callers](docs/spatial-map.md). |
| **What deserves a closer look?** | **Did the test hit my change?** |
| [![Flask health report ranks functions by complexity](docs/deep-read/flask/health.webp)](docs/deep-read/flask/health.webp) | [![Imported coverage for the checkout example](docs/assets/review/lcov.png)](docs/checkout-lab.md) |
| **Health** flags complex functions, dependency cycles and uncertain links. | **Run** pairs imported coverage with source. [Try the checkout lab](docs/checkout-lab.md). |

## How fast can I move around?

On a **24,000-line** Rust file, we measured two optimized runs with 100 jumps and 100 cross-file previews each.

| First readable frame | Line jump · p95 | Definition preview · p95 |
| :---: | :---: | :---: |
| **16–41 ms** | **3.4–14 ms** | **2.1–9.8 ms** |

These are headless app timings on a generated file with an existing index. Startup, indexing and GPU display time are excluded. [Reproduce the benchmark](docs/deep-read/VALIDATION.md)

## Downloads

**[Preview 6](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.6)** bundles the desktop app, CLI and sample project. Try **Code → Values** to trace a local variable, or **Review** to compare a patch against its prompt.

| Download | Open after extraction | Verify |
| --- | --- | --- |
| [Linux · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz) | `RepoWalk Desktop` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz.sha256) |
| [Windows · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip) | `RepoWalk Desktop.exe` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip.sha256) |
| [macOS 12+ · Apple silicon and Intel](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz) | `RepoWalk.app` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz.sha256) |

Extract the whole archive and open the included `sample` folder. Windows may show an unknown publisher warning. The Mac app is ad hoc signed without Apple notarization.

[Watch the 60-second launch film](https://hassanraza-ai.github.io/repowalk/#launch) · [Full reference](REFERENCE.md) · [Architecture](docs/architecture.md) · [Contributing](REFERENCE.md#contributing)

---

[Apache-2.0](LICENSE) · Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk).

## Local integrations

Open a saved line and inspect local reports with the [VS Code extension](editors/vscode/README.md). Query an existing index through the [read-only MCP adapter](integrations/mcp/README.md). Both are development previews on this branch.
