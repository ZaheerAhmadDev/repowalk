# Follow a call through Flask

These screenshots come from RepoWalk Desktop on Linux. The example uses [Flask 3.1.2](https://github.com/pallets/flask/tree/3.1.2) with 229 indexed files. The index supplies the links and measurements. You can follow this walkthrough offline without a model.

## Open a checkout

Select **Open Git worktree** on the welcome screen or choose **Switch** in the toolbar. In a narrow window, use the folder icon. Pick the checkout or a folder inside it. RepoWalk opens the nearest working tree, including a linked worktree with a Git metadata file. **Open folder** keeps the exact folder you choose.

![RepoWalk welcome screen with the Git worktree picker](assets/continuity/open.webp)

## Find the starting file

**Overview** points to `src/flask/app.py`. The size bars show how the files are distributed. The component links separate exact matches from name matches.

![Flask overview with entry point and component sizes](assets/continuity/overview.webp)

Choose **Explore dependencies**. The center card is the current file. The left column shows who uses it, and the right column shows what it uses. Choose **Calls** to exclude imports. **Exact only** hides uncertain matches.

![Incoming and outgoing links for app.py](assets/continuity/map.webp)

## Follow a call and come back

See [how the map grows as you follow two callers](spatial-map.md#follow-two-callers-in-flask). The first node keeps its place while the blue highlight follows your selection.

Open **Inspector**, choose **Uses**, and select `ensure_sync`. The panel stays on Uses. The next row shows the call to `async_to_sync`. Choose the name to follow it or **L976** to read the call site.

![Inspector showing app.py, ensure_sync and the call at line 976](assets/continuity/inspector.webp)

**Trail** lists recently visited files and symbols. It may include manual jumps, so use the evidence rows to verify a call. **Back** and **Forward** also work across views. Use **Alt+Left** or **Alt+Right** outside text fields. The workspace remembers up to 100 destinations for the current repository. Opening a different repository starts a fresh history.

## Choose what to review

In **Health**, start with the most complex functions, then try the cycle groups, uncertain links or unread variables. Filter by file or name and select a row to open the source. In this snapshot, `register` has a cyclomatic complexity of 20. The bars compare functions within this repository.

![Ranked functions and confidence totals in Health](assets/continuity/health.webp)

## Play a path

In **Explore → Flow**, pick two endpoints or try the suggested path. Suggestions use indexed calls and can include name matches. Confirm the relationship at the source before drawing conclusions about runtime behavior.

![Flow offering a path from the current index](assets/continuity/flow-start.webp)

Step through the path, play it, or open the source for the selected step. **Entrypoint waves** groups reachable functions by call distance. **Feature** follows an entry point to a chosen depth. Each tab remembers its last step.

![Three steps of a call path with playback and source details](assets/continuity/flow.webp)

## Read the diagrams

Drag empty space to pan, scroll to zoom and choose **Fit all** to reframe. Hover a relationship to follow its direction. **Settings → Reduce motion** disables animated transitions and moving markers.

| View | What to look for |
| --- | --- |
| [Control flow](assets/continuity/control.webp) | Choose a function, then follow branches, returns and loops. |
| [Types](assets/continuity/types.webp) | Related classes and fields share module headings. Drag a group to separate overlapping links. |
| [Modules](assets/continuity/modules.webp) | Narrow the view by path or kind. Check the visible node limit before interpreting a large graph. |
| [Directory](assets/continuity/directory.webp) | Follow parent and child folders through the tree. |
| [File links](assets/continuity/files.webp) | Explore direct imports or include indirect links when available. This Flask index has no resolved file-to-file imports. You can still browse the files. |

![Flask type cards grouped into columns](assets/continuity/types.webp)
