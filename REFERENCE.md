# RepoWalk reference

[Back to RepoWalk](README.md) · [Deep Read](docs/deep-read/README.md) · [Gallery](#repowalk-in-pictures) · [CLI](#cli) · [Keyboard shortcuts](#keyboard-shortcuts)

## Quick start

**[RepoWalk 2.1 Preview 6](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.6)** includes the desktop app, command line and a small example project. Extract the entire archive, launch the app and choose the included `sample` folder. No Rust installation is required.

| Download | Open after extraction | Verify |
| --- | --- | --- |
| [Linux · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz) | `RepoWalk Desktop` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-linux-x86_64.tar.gz.sha256) |
| [Windows · x86-64](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip) | `RepoWalk Desktop.exe` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-windows-x86_64.zip.sha256) |
| [macOS 12+ · Apple silicon and Intel](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz) | `RepoWalk.app` | [SHA-256](https://github.com/hassanraza-ai/repowalk/releases/download/desktop-v2.1.0-preview.6/RepoWalk-macos-universal.tar.gz.sha256) |

Windows may show an unknown publisher warning. The Mac app is ad hoc signed and has no Apple notarization. Run `repowalk --version` to check for `2.1.0-preview.6`.

**Try it** in **Explore → Graph → Connections**. Search for `a.rs`, follow the import to `b.rs`, then open the source. [Follow the same steps with screenshots](docs/desktop-walkthrough.md).

**New in Preview 6** · Read a call in Code, trace an argument to its parameter and inspect the inputs of a simple return. [See the checks and limits](docs/understand-verify/PREVIEW6.md).

**Earlier in Preview 4** · Follow callers in Inspector without losing earlier branches. Back and Forward change the selection on the same map. Zoom into Graph to read indexed names.

[![Flask showing ten connected functions after two callers are expanded](docs/assets/spatial/hop2.webp)](docs/spatial-map.md)

[Follow two callers in Flask](docs/spatial-map.md) · [Explore Health, Flow and diagrams](docs/continuity-guide.md) · [Browse the gallery](https://hassanraza-ai.github.io/repowalk/#workspace)

### CLI for Docker

The [GitHub Packages image](https://github.com/users/hassanraza-ai/packages/container/package/repowalk-cli) contains the Linux x86-64 CLI from the same release. [Map a local project with a read-only mount](docs/cli-container.md).

```sh
docker run --rm --network none ghcr.io/hassanraza-ai/repowalk-cli:2.1.0-preview.4 --help
```

### Build from source

Build this fork from source with [Rust 1.96 or newer](https://rustup.rs/). The GUI needs a graphical desktop session. The CLI examples below do not open a window.

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo run --locked --release -p repowalk-gui -- ./fixtures/sample
```

Use `.` to explore RepoWalk itself, pass a different directory, or open one from the app. The first build downloads Rust dependencies; the analysis itself runs locally.

## Video tutorials

[![A field guide to Flask with RepoWalk](site/media/flask.png)](https://hassanraza-ai.github.io/repowalk/tutorial.html)

**[Watch the English field guide · 15:08](https://hassanraza-ai.github.io/repowalk/tutorial.html)** · [MP4](https://hassanraza-ai.github.io/repowalk/media/RepoWalk-Flask.mp4) · [Captions](site/media/flask.vtt) · [Run the lab](https://hassanraza-ai.github.io/repowalk/tutorial.html#lab)

Why can Flask return a message twice after removing it from the session? Explore [Flask 3.1.2](https://github.com/pallets/flask/tree/3.1.2), follow six possible callers, run two real tests and compare their coverage. The 19 chapters also cover Git history, diagrams, CLI reports, optional models and saving a review.

[Watch the 60-second launch film](https://hassanraza-ai.github.io/repowalk/#launch) · [Landscape 16:9](https://hassanraza-ai.github.io/repowalk/media/launch-landscape.mp4) · [Portrait 9:16](https://hassanraza-ai.github.io/repowalk/media/launch-portrait.mp4)

## Earlier checkout lab

**[Watch with chapters](https://hassanraza-ai.github.io/repowalk/checkout.html)** · [Download MP4](https://hassanraza-ai.github.io/repowalk/media/RepoWalk-Tutorial.mp4) · [English captions](site/media/en.vtt) · [اردو سب ٹائٹل](site/media/ur.vtt) · [Commands and exercise](docs/checkout-lab.md)

A Python checkout test passes, yet it skips the new shipping fee. Follow the patch through the dependency map, import the test results and check the price of an international order. The video alternates spoken Urdu and English, with complete subtitles in both languages.

| 01:36 · Read the patch | 02:38 · Trace calls | 05:02 · Inspect coverage |
| --- | --- | --- |
| [![Two new callers in the architecture comparison](site/media/compare.webp)](site/media/compare.webp) | [![Checkout and its three dependencies](site/media/atlas.webp)](site/media/atlas.webp) | [![Line 13 missed by the first test](site/media/before.webp)](site/media/before.webp) |

At **06:56**, [check the second run](site/media/after.webp). The new assertion verifies 865 cents and raises coverage of the shipping calculation from 9 to 11 of 12 statements. Can you cover the remaining [zero-weight case](site/media/source.webp)?

## RepoWalk in pictures

[Browse the 24 desktop screenshots](https://hassanraza-ai.github.io/repowalk/#workspace)

| Where does this call come from? | What changes when I go back? |
| --- | --- |
| [![Three callers of ensure_sync and one outgoing link](docs/assets/spatial/base.webp)](docs/assets/spatial/base.webp) | [![Back selects process_response without removing the new callers](docs/assets/spatial/back.webp)](docs/assets/spatial/back.webp) |
| **Inspector** places callers on the left and callees on the right. | **Back** keeps all ten nodes and the source links available. |

| Which symbols are connected? | Where should I investigate? |
| --- | --- |
| [![Zoomed Flask graph with indexed symbol names](docs/assets/spatial/zoom.webp)](docs/assets/spatial/zoom.webp) | [![Health ranks complex functions and shows uncertainty](docs/assets/continuity/health.webp)](docs/assets/continuity/health.webp) |
| **Graph** shows names at full zoom in Force and Layered. | **Health** links complexity, cycles and uncertain calls to source. |

**Follow a call in Flask.** Open **Explore → Graph → Connections** to see callers, callees and each link’s confidence. Search across the filtered graph, including nodes outside the 400-node overview. [See the illustrated walkthrough](docs/desktop-walkthrough.md).

[![Flask connections centered on register_blueprint](docs/assets/graph-workspace/connections.webp)](docs/desktop-walkthrough.md)

These desktop screenshots follow an example checkout feature. Select an image to see the source lines and labels at full size.

| Where should I start? | Which functions need a closer look? |
| --- | --- |
| [![Overview suggests main.py and groups the orders and shipping components by size](docs/assets/review/workspace.png)](docs/assets/review/workspace.png) | [![Health ranks modules by complexity and lists functions worth inspecting](docs/assets/review/health.png)](docs/assets/review/health.png) |
| **Overview** suggests an entry point and maps links between components. | **Health** shows where complexity is concentrated. |

| What happens after a click? | Where does the request go? |
| --- | --- |
| [![A TypeScript click leads to a possible Python checkout route, with unresolved calls marked as gaps](docs/assets/review/journey.png)](docs/assets/review/journey.png) | [![Two local Git checkouts share a checkout path, with the Python route open at its commit](docs/assets/review/service-evidence.png)](docs/assets/review/service-evidence.png) |
| **Find evidence** follows a click to a possible API handler and marks gaps. | **Services** matches request paths across local repositories and opens the committed code. |

| What changed in this patch? | Which lines did the test cover? |
| --- | --- |
| [![Before and after maps show new links from api.py and test_checkout.py to checkout.py](docs/assets/review/review-map.png)](docs/assets/review/review-map.png) | [![Imported LCOV data shows hits and misses in the shipping function beside its dependency map](docs/assets/review/lcov.png)](docs/assets/review/lcov.png) |
| **Changes** shows how a patch adds two callers to checkout. | **Run** shows which shipping lines the imported coverage report recorded as executed. |

| Where does this value come from? | What can I learn offline? |
| --- | --- |
| [![The total combines subtotal and fee, with a possible link to a later localStorage read](docs/assets/review/value-storage.png)](docs/assets/review/value-storage.png) | [![The Ask inspector separates offline evidence from the editable prompt for a local model or hosted API](docs/assets/review/ask-panel.png)](docs/assets/review/ask-panel.png) |
| **Trace** follows the basket total from a calculation to a possible storage read. | **Ask** shows offline findings and lets you review a prompt before sending it to a model. |

[Walk through all 39 screenshots and run the examples locally](docs/workspace-gallery.md)

## Explore in Atlas

Choose **Open Git worktree** and select a checkout or a folder inside it. Fresh repositories open in **Overview**. Choose **Explore dependencies** to start at a likely production entry point. Atlas favors files with more mapped links and breaks ties by path. A restored session keeps its previous mode. Select **Explore** and **Atlas** in the toolbar to return.

1. Click the repository name above the map for a size overview and full contents. Browse folders, files and symbols. **Tour** suggests a reading order and **Repo 101** explains structure and health.
2. Follow **Used by** to callers and importers, or **Uses** to dependencies. File views show internal calls by target symbol. Folder views show links across the folder boundary. Select a neighbor to refocus, or use **Back** and breadcrumbs. The lists below the map include every mapped neighbor.
3. Filter calls and imports. **Exact only** uses static resolution, including unique matches in a shared directory. This cannot establish runtime behavior. Ambiguous and missing endpoints stay out of traversal. Click **Evidence** rows to open the caller at its indexed line, or the importing file when line data is absent.
4. **File impact** follows reverse dependencies through cycles and lists potential dependents by shortest hop count. Select **Symbol impact** to restrict traversal to that definition. Use **Path** to inspect individual hops and confidence. Test names only suggest associations. Changing filters also changes the impact analysis.
5. Use **/** to search and right-click a result for **Explore in Atlas**. Reopen the repository to refresh after changes.

**Inspector** keeps source and map side by side. Select a line to focus the enclosing symbol. The × marker counts indexed incoming call sites under the current filters. Source highlighting is line-based and previews clip individual lines at 2 KiB. Choose **Summary** for facts, **Used by** or **Uses** for neighbors and supporting lines, **Impact → Tests only** for likely tests, or **Run** for sites in an imported trace. **Ask** prepares an editable prompt locally.

In Inspector, drag empty space to pan and scroll to zoom. **Fit all** shows every branch. **Restart here** starts a fresh map at the selection. The map holds up to 300 nodes. Changing filters or opening a different repository starts a new map.

The gear menu changes theme, spacing and interface scale. **Reduce motion** skips widget transitions and the graph search pulse. Use **Reset Zoom** for the default interface size. The percentage on the map controls its camera separately.

### Explore inside a map node

Choose **Drill down** to reveal folders, files, definitions, methods and indexed variables where available. Outside Inspector, zooming past 160% also opens this view. Pick **Control flow** to follow the selected function or **Trace** beside a binding to follow its value. **Back** restores the previous position and filters. **Group by component** bundles external neighbors by package or top folder. Check the individual source sites in Evidence. [See the basket example](docs/workspace-gallery.md#go-from-a-class-to-a-stored-value).

## Investigate a feature

Use **Find evidence** in Overview, Search or Quick Open. Enter a name like `checkout` to find definitions, calls, imports and variables. Choose **Trace** on a variable to step through that binding’s indexed reads and writes. Reverse order helps trace back from a return statement. In Python and JS/TS, follow either direction through simple assignments, arithmetic, concatenation, resolved positional parameters and direct returns. Storage links pair literal keys in the same file for browser local/session storage or Python `cache.get` and `cache.set`. Inspect both lines. A match cannot prove the runtime store, order or branch taken. Dynamic keys and nested calls can leave gaps. Try tracing `total` in [examples/basket](examples/basket/totals.ts).

For Python, JavaScript and TypeScript, **Possible value transfers** shows direct assignments, simple positional arguments and calls assigned to a variable when the callee returns a named binding. Click a linked binding to follow it, or a line number to open the source. The local worker checks up to 25,000 indexed statements and records at most 25,000 transfers. It supports simple parameter annotations. It skips ambiguous calls, spread arguments, destructured parameters and unsupported signatures. Complex or multiline expressions can leave gaps. A name-only match may be wrong.

Expand **Example questions · offline** and edit the name before selecting **Find**. Try “Who calls checkout?”, “What if I remove checkout?”, “Why does checkout exist?” or “Where does postage come from?”. Pick a matching definition or binding. “Where should I start?” opens the guided tour. “What changed today?” opens Git commits since local midnight. Unsupported questions use ordinary search. The templates never call a model.

**Scan disk and find** reads supported source files on demand. Leave the query blank to list inferred routes, requests, flags, environment and config keys, and storage names. The scan recognizes limited literal patterns such as `app.post("/checkout")`, `fetch("/checkout")` and `os.getenv("REGION")`. Check the source for similarly named APIs. Each file is limited to 2 MiB, the scan to 50,000 references and the results to the best 300 matches. The scan excludes unsaved buffers.

Choose **Follow** next to a request or route. RepoWalk groups matching literal paths and shows possible middleware, handlers, calls, storage and configuration references. Open a step to inspect the source. Same-file DOM listeners and JSX handlers can lead into a request when a unique named function matches. Search also recognizes selected Django model and query forms, SQLAlchemy tables and model queries, and named Prisma operations. These are syntax matches. They exclude query arguments and SQL contents. Only unique named callbacks in the registering file can start a call trace. Check HTTP methods, service boundaries and actual execution separately. The trace stops after four call levels or 160 steps.

Open **Inspector** beside an Atlas map to browse source. Select a line to focus its innermost definition. **Pin map** saves the current location, lens, zoom and filters under **Saved**, scoped to this checkout. **Canvas only** hides the side panels until Escape. Drag to pan, scroll to zoom and select the percentage to reset. When reopening the same session, RepoWalk restores your map and inspector. Symbols that are missing or ambiguous cannot be restored.

## Review local changes

**Overview → Services** scans the local HEADs of two to six Git checkouts. Select either end of a literal request/route match to see its committed source. Project identity uses the canonical local path. Hosts, HTTP methods, proxies and deployment are unverified. **Changes → Timeline** compares up to eight recent local snapshots for the open project. Adjacent rows may span merges. [Try both with the example services](docs/workspace-gallery.md#follow-a-request-across-two-checkouts).

**Changes** uses the installed Git command. Compare local commits, branches, staged files or disk changes including untracked files. **History** lists up to 100 commits affecting the opened project. **Remember HEAD** stores a commit ID as a baseline. Select **Compare** to refresh. Review only repositories you trust with your local Git configuration.

Use **Review tour** to step through grouped changes. The top-level files come first, followed by folders and a final group of likely tests. Each stop suggests what to verify.

Choose **Compare architecture** to independently resolve both sides of a patch. The two maps share a camera, a focus file and matching positions. A missing link leaves a gap. Select a neighbor to refocus both maps or search the file picker. **Consequences only** hides unchanged context. **File links** lists all relationships. Hover for exact and inferred counts. Check cycle groups, functions with no remaining resolved calls, and potential effects on entry points or tests. Select a link or consequence to read the corresponding side of the comparison. The view shows call lines, actual internal cycle links, a former caller for lost definitions, or one shortest route to a changed file. **Review patch** opens a related changed file when present. Imports without line numbers show the file beginning. Results use supported local Git sources only, with up to 20,000 source files or 128 MiB per side and 2 MiB per file. Comparisons read the working tree on demand. Select **Compare** again after further edits. Test associations do not measure execution.

**Before / after** aligns definitions, calls and imports within the selected file. Related calls match changed names and may refer to different definitions. **Source diff** shows the patch. **Explore file impact** uses the currently indexed repository. Reopen after editing to refresh the index. Deleted definitions and other revisions may have different callers.

### Import a call trace

In **Explore → Atlas**, focus a file, choose **Runtime**, paste JSON and click **Match trace**. Use one run per import. The example below illustrates the format.

```json
{"run":"example","revision":"abc123","test":"test_checkout","calls":[{"file":"main.py","line":8,"target":"orders/checkout.py:7"}]}
```

For line counts, open **Runtime → Line coverage**, paste [example LCOV](docs/example-coverage.info) and select **Load coverage**. Use **Inspector → Run** to see the selected file or function. Only exact repository-relative `SF` paths and in-range `DA` records are matched. `TN` is the optional test label. Zero, positive counts and missing records are distinct. Repeated entries for the same file, test and line are summed. Check the revision yourself. The app keeps these measurements in memory and never executes the project.

For call traces, use repository-relative paths, one-based source lines and the target definition ID. The test label is optional. The importer counts repeated calls and skips ambiguous or missing sites. Verify that the reported revision matches your checkout. The overlay trusts the supplied run metadata. Static links missing from the trace can still execute. Click a connection dot to open supporting source. Trace data stays in memory and clears on project switch.

## Share an architecture guide

Choose **Export → Architecture report to Markdown** or run `repowalk report . > repowalk-architecture.md` at the repository root. The source guide links to the reading order and hotspots, with relative file links and line anchors. The report records local HEAD at export if Git is available. The index can also contain uncommitted code. Keep the Markdown beside its source tree and review it for sensitive names before sharing.

## Optional explanations

**Ask AI** starts with an offline summary and source links. Its editable context includes names, paths and static links. Check these for sensitive identifiers. Edit the question, redact anything sensitive and choose **Send**. **Copy prompt** also works offline. Cancel stops the local request process. A provider may already have received the prompt. Generated text can be wrong. Check it against Evidence. The index and reports never consume model output.

**Inspector → Ask** keeps the draft beside the map while you navigate. The focus stays pinned until you choose **Replace with current selection**. A new project clears the draft and any answer. Hosted mode can append neighboring definition names to the editable preview. The revision identifies HEAD when indexing finished. Changes on disk can differ. The panel distinguishes exact static evidence, name matches, unknowns and generated explanations. Neither the draft nor the answer is saved across sessions.

Sending uses Python 3.10+ on PATH and an OpenAI-compatible chat completions endpoint. No Python packages or model weights ship with the app. Configure the environment before launching.

| Choice | Configuration |
| --- | --- |
| Local model (default) | Run a local server bound to loopback. The helper posts to `http://127.0.0.1:11434/v1/chat/completions`. Set `REPOWALK_LOCAL_PORT` to change the port. Enter the installed model name or set `REPOWALK_LOCAL_MODEL`. The suggested name is `qwen2.5-coder:3b`. |
| Hosted API | Set `REPOWALK_API_URL` to the full HTTPS chat completions URL and supply `REPOWALK_API_KEY` through your environment. Enter the provider model name or set `REPOWALK_API_MODEL`. Only send material you are allowed to share. Provider costs and retention policies apply. |

The initial context is capped at 4,000 characters. The edited prompt including the question is limited to 6,000. The helper requests up to 600 output tokens, uses a 90-second socket timeout and does not follow redirects. Closing the window does not retract a sent request.

## A first walkthrough

| Start with a question | Try this |
| --- | --- |
| Where do I begin? | Open **Atlas** and select **Tour**. Follow the full reading order with **Previous** and **Next** or **K** and **J**. Each stop explains why the file matters. |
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
repowalk explain src/checkout.py:84  # containing declaration in the current project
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

On this development branch, `explain` accepts a repository-relative path with a one-based line. An exact declaration ID takes priority. Inside a function, RepoWalk chooses the smallest enclosing declaration and reports ties. For a range, use `repowalk explain-selection --at src/checkout.py:84 --end 86:10`. To query a saved local index from a client, see [serve --mcp](integrations/mcp/README.md).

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
cargo test --workspace --locked
python3 -B scripts/test_ask.py
cargo clippy --workspace --all-targets -- -D warnings
```

---

## Roadmap

See the [workspace roadmap and agent handoff](docs/workspace-roadmap.md) for the active plan, progress and verification steps.

Shipped in 2.0: TypeScript / JavaScript, SVG graph export, control-flow / types / modules diagrams, usage and reference panels, notes, light theme, repo 101, a force ⇄ layered graph layout toggle, and CI guardrails.

Shipped since 2.0: **U1 session persistence** — a relaunch reopens the last repository, its tabs, the chosen theme and the graph layout; the Open dialog lists recent repositories; a comfortable/compact density toggle lives in the View menu. **U2 reading view** — `Ctrl+E` (or the **Read** segment) stitches a file's symbols, reading order, selected-symbol callers/callees, usage split and diagram/flow jumps into one page.

**U3 Search and U4 graph navigation** — use **Regex (.*)** in Search for symbol names and file paths, or the `.*` toggle in `Ctrl+P` for file paths. Right-click a symbol result to find its call sites, split into resolved and name-only matches. Double-click a result to center it in Graph. In the layered layout, click a collapsed module to zoom into it, then use the breadcrumbs to go back. **Browse folders** also works without collapsed modules.

Remaining work in the [v3 plan](docs/v3-plan.md) includes font scaling, richer syntax highlighting, and caller markers.

Automatic refactoring and web ports remain outside this desktop workflow.

---

## Contributing

Contributions are welcome. Look for small, labeled issues to get started, and open an issue before large changes. Please run `cargo test` and `cargo clippy -- -D warnings` before opening a PR. See also the [architecture map](docs/architecture.md) and [v3 design plan](docs/v3-plan.md).

## License

[Apache-2.0](LICENSE). This is Hassan Raza’s fork of [RepoWalk by Zaheer Ahmad and contributors](https://github.com/ZaheerAhmadDev/repowalk).
