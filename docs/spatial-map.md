# Graph labels and Inspector map continuity

Base `c30a5b3`. Task `RW-SPATIAL`.

- [x] Replace the graph adapter's generated node numbers with the indexed symbol, file or module name. Check full captions after graph updates and zoom.
- [x] Preserve Inspector node positions and evidence edges as callers and callees are expanded. Add new nodes beside the selected node, reuse existing nodes across branches and cycles, and keep Back and Forward on the same map.
- [x] Support panning, zooming, fitting and an explicit restart. Bound the scene, keep large neighbor lists accessible and invalidate stale evidence on filter or repository changes.
- [x] Check the caller-first interaction, expanded-map navigation, and real desktop rendering. Run formatting, workspace tests and Clippy.

## Follow two callers in Flask

In **Explore → Atlas**, open **Inspector**. These screenshots use [Flask 3.1.2](https://github.com/pallets/flask/tree/3.1.2).

1. Start at `ensure_sync` in `src/flask/app.py`. Three callers appear on the left and `async_to_sync` on the right. **Used by** lists the remaining callers.

   ![Five nodes around ensure_sync](assets/spatial/base.webp)

2. Select `process_response` on the left. Its caller `finalize_request` appears one column farther left. The original siblings and outgoing call stay connected.

   ![Seven nodes with process_response selected and ensure_sync still in the original column](assets/spatial/hop1.webp)

3. Select `finalize_request` from **Used by**. The blue selection moves again. The map now includes ten nodes.

   ![New callers at the far left and async_to_sync still at the far right](assets/spatial/hop2.webp)

4. Press **Back**. All ten nodes remain. Select a dot on an earlier connection to open the supporting source.

   ![Back selects process_response on the same ten-node map](assets/spatial/back.webp)

The camera can zoom out or pan to reveal a new branch. Drag empty space to pan, scroll to zoom, or choose **Fit all** to see the whole map. **Restart here** starts a fresh map at the selected symbol. The map holds up to 300 nodes. Changing link filters, loading another trace, switching repository or jumping outside the explored neighborhood starts a new map.

## Check names at full zoom

Open **Explore → Graph**, choose **Layered** or **Force**, and zoom in with Ctrl+scroll. The labels use the indexed names. For instance, the screenshot shows `CustomFlask`, `session_transaction` and `create_app`.

![Flask graph at full zoom with indexed function and class names](assets/spatial/zoom.webp)
