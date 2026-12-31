# Deep Read

Deep Read is the Code workspace in [Preview 6](../../README.md#downloads). Later changes on the roadmap branch require a source build. The [implementation plan](PLAN.md) describes the design. The [handoff](HANDOFF.md) records implementation and validation. The original [interactive study](concept.html) uses hand-authored examples from Preview 4.

## Try it in RepoWalk

From a checkout of this branch, run the following command.

```sh
cargo run --locked -p repowalk-gui -- . --code crates/gui/src/atlas/mod.rs:93
```

The GUI accepts a repository directory followed by an optional `--code` and an indexed relative path with an optional one-based line number. You can also open a folder in the app and select **Explore → Code**. Double-clicking an Inspector source row opens the same location. The earlier reading view is available under **Summary** or Ctrl+E. **Edit** opens the existing editor with your current buffer.

![Code in the desktop application](reader.png)

### Why does the selection change when an Inspector connection is missing?

1. Find `self.spatial.follow` in `Atlas::go`. Lines move between revisions. The current selection is blue, enclosing guards are green and the gutter marks them with a question mark.
2. Select the method. **Peek** previews the definition. **Pair arguments** shows the order. The `spatial` field has type `Map`. A same-file method with the name `follow` takes a different argument list.
3. Click `id` inside the call and use **Follow argument**. In `Map::follow`, the destination is named `to`. Choose its use in `self.link` and follow that argument again. In `Map::link`, the destination is called `next`. The first parameter named `id` represents the origin.
4. Use **Back** to return to the original call. Open **What if**, set all three guard outcomes to true and keep the scenario for comparison. Change the innermost condition to false. The connection attempt is skipped while the assignment to `self.current` remains possible. Outcomes are assumptions. The program has not been executed.
5. Switch to **Trail** and save a question. Open **Saved** to reorder the stops, resume one or copy a Markdown walkthrough. GitHub origins with an ordinary HTTPS or SSH URL get commit links when the saved buffer matches the commit. Other repositories get relative paths. Unsaved or differing buffers are labeled locally. A changed range reopens at an approximate line with a warning.

### Read a long file

**Outline** lets you filter definitions, inspect a proportional file strip and fold routines. API and test filters use language and naming conventions. The suggested start is a hint. Use Find to reach hidden matches. **Grow** and **Shrink** move through enclosing syntax. **Pin** keeps a snapshot of a selected passage above another location. **Focus** hides the detail pane. **Locate in graph** opens the enclosing symbol in the existing Graph.

| Action | Shortcut |
| --- | --- |
| Move by line | Up or Down |
| Expand or shrink the syntax selection | Alt+Up or Alt+Down |
| Navigate the shared history | Alt+Left or Alt+Right |
| Find within the file, then find next | Ctrl+F, Enter |
| Copy selected range | Ctrl+C |
| Close a definition preview | Escape |
| Edit and save | Edit, Ctrl+S |

### Use evidence

- **Line** shows the call, enclosing conditions and nearby effects. A guard can be necessary without being sufficient. The reader does not infer runtime values.
- **Values** links scoped occurrences, assignment inputs and direct argument positions. Transformed inputs may differ from the resulting value. Unresolved receivers, indirect calls, spread arguments and mismatched parameter lists can prevent a jump.
- **Function** summarizes explicit exits, field writes, calls and decisions. The current index supplies available complexity metrics and incoming links. Related test files are leads for review.
- **What if** filters up to 150 effects by the selected condition outcomes. Loops, dispatch, exceptions and paths through other functions can change what actually runs. The list follows source order.
- **Run** opens the existing Runtime importer. For [call JSON](../example-trace.json), use the full Git commit as the revision. For [LCOV](../example-coverage.info), enter the corresponding commit when importing. Verify the open file against Git. A missing or mismatched revision cannot establish line hits in Code. Load another trace to compare ordered events. Duplicate and unmatched positions are retained. The importer trusts the run label supplied by the person recording it.
- **Changes** compares Git versions, including the working tree on disk. Open the effects section, check calls and writes whose conditions changed, and review one hunk at a time. Move to Code for working-tree source. Multiple identical effects in a function may be omitted from automatic alignment. The full diff remains available.

### Language coverage and privacy

| Capability | Scope |
| --- | --- |
| Source, Find, copy, history, notes | Loaded UTF-8 files |
| Grammar and scope analysis | Rust, Python, JavaScript, TypeScript, TSX and Go through the bundled parsers |
| Tested assignment relationships | Rust, Python, JavaScript and TypeScript |
| Method receiver hints | Direct Rust self and declared self fields with a supported type |
| Cross-file parameter matching | Unique indexed candidates with supported positional parameters |
| Conditions | Recognized if/else, selected loops and preceding simple early exits |

Keep the checkout indexed after changing definitions. Source analysis follows the local editor buffer while repository links come from the last index. The reader caps large scope traversal at 16,000 named nodes. Individual rendered lines are clipped at 8 KiB. Edit opens the full buffer.

All reading actions work offline. **Ask about selection** opens a draft. Locations and counts omit source excerpts. On the roadmap branch, Selected source only adds up to 1,400 characters from the selection. Choose Include selected source and related lines to include nearby evidence too. Remove anything sensitive in the preview. Choose the existing local or hosted provider and explicitly send to request an explanation. Generated answers are labeled and matching citations link back to source. Saved trails use the desktop app's local storage. Exporting a trail copies text to the clipboard.
