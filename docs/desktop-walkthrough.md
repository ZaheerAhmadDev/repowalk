# Explore a repository in RepoWalk

Start with [the desktop download](https://hassanraza-ai.github.io/repowalk/#install). The screenshots in this guide use Flask 3.1.2. To try the same controls on a smaller project, choose the **sample** folder included in the desktop download.

## Try the bundled sample

Open the sample folder and choose **Explore → Graph**. Search for `a.rs` and select the file result. The two arrows show an import cycle between `a.rs` and `b.rs`. Click the center card to read the source, including the line that imports `b`.

| Trace the cycle | Read the file |
| --- | --- |
| ![Both import directions between a.rs and b.rs](assets/graph-workspace/sample-graph.webp) | ![The sample a.rs source opened from its center card](assets/graph-workspace/sample-source.webp) |

## Start at the overview

Open a checkout. Look at the suggested starting file, the number of entry points, and the components with the most source lines. For Flask, choose **Explore dependencies** on `src/flask/app.py`.

![Flask overview with file counts, a suggested starting file, component sizes and cross-component references](assets/continuity/overview.webp)

## Check a dependency in Atlas

Read from left to right. The middle card is the file you are inspecting. The left side shows files that use it. The right side shows what it uses. Select a linked file or inspect the evidence table to see the source location and how the analyzer identified the link.

![Atlas with app.py in focus and call sites below](assets/continuity/map.webp)

## Expand a caller in place

Open **Inspector**. At `ensure_sync`, follow `process_response` and then `finalize_request`. The two new columns appear on the left. Press **Back** to return to `process_response` with both branches still visible. [See the four steps](spatial-map.md).

![Flask callers and links after pressing Back](assets/spatial/back.webp)

## Follow one call at a time

Open **Explore → Graph → Connections**. Type `register_blueprint` and choose a definition. File paths distinguish names that appear more than once. Click a card on either side to move the focus. **Back** retraces your steps. Click the center to open the source when a location is known.

A dashed link and question mark indicate an uncertain match. **Exact only** filters these out. **Filters** narrows the graph by module, path, language or kind. **Browse folders** changes the scope. In this checkout the unrestricted graph has 1,020 nodes. Connections searches that entire filtered set. The Force and Layered overviews show at most 400 nodes at once.

![Connections centered on register_blueprint with paged possible callers on the left and a possible callee on the right](assets/graph-workspace/connections.webp)

## Switch perspective

Choose **Force** to look for hubs. Choose **Layered** to inspect the direction of dependencies. Zoom in for the indexed name, hover for source details, click to focus, or press Escape to clear a selection. Drag the canvas to pan, use Ctrl and the wheel to zoom, or select **relayout** to start over. Open **Key** for module colors.

| Force | Layered |
| --- | --- |
| ![Force layout with hub captions](assets/graph-workspace/force.webp) | ![Layered layout wrapping the widest levels into rows](assets/graph-workspace/layered.webp) |

## Trace a sequence

Open **Flow** and select two endpoints or use a suggested path. If a path exists, play it, pause, or step through it. Use **Entrypoint waves** for all reachable calls at each depth.

![Flow with the selected path and playback controls](assets/continuity/flow.webp)

## Recover a diagram

In **Diagrams**, select a function, type, module, folder or file view. Drag a node to reposition it. **Fit all** brings the entire layout into view while retaining your edits. Click the percentage for 100% zoom. **Reset layout** also restores the original positions. The same controls are available on Flow canvases.

| Directory | File links |
| --- | --- |
| ![Folder hierarchy with containment lines](assets/continuity/directory.webp) | ![Grouped file cards with file name and size](assets/continuity/files.webp) |

| Modules | Types |
| --- | --- |
| ![Module boxes with size, kind and import links](assets/continuity/modules.webp) | ![Types with separate names, kinds and members](assets/continuity/types.webp) |

## Adjust the display

The gear menu includes light and dark themes, compact and comfortable spacing, interface scaling and reduced motion. This is the same Flask neighborhood in compact mode with the light theme.

![Compact Connections view in the light theme](assets/graph-workspace/light.webp)
