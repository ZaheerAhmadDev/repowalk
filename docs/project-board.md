# RepoWalk project board

Use this snapshot to choose a workflow or find a contribution. The [roadmap ledger](understand-verify/STATUS.md) links each requirement to its evidence. The [task records](../board/tasks) contain individual verification notes.

## Workflow

```mermaid
flowchart LR
    A["Index a local project"] --> B["Find an entry point"]
    B --> C["Follow calls and values"]
    C --> D["Review a change"]
    C --> E["Save a reading trail"]
    D --> F["Check test evidence"]
    E --> G["Share source locations"]
```

Start with the [desktop walkthrough](../README.md#try-deep-read) or [CLI sample](../README.md#try-the-cli). Follow source links to check each inference. Recorded test results can add evidence about which paths actually ran.

## Kanban snapshot

| Available in source | Needs validation | Next check |
| --- | --- | --- |
| [Navigation and search](understand-verify/SEARCH.md) | Broad queries can exceed 100 ms at p95. | Repeat the [resident search comparison](understand-verify/SEARCH.md#ascii-prefix-and-path-scoring) on controlled hardware. |
| [Code and definition previews](understand-verify/DESKTOP-SCALE.md) | File-open times vary across machines. | Measure first-frame time and target readiness separately on native desktops. |
| [Feature Explorer](understand-verify/FEATURES.md) and [Review](understand-verify/REVIEW.md) | Developer task completion and confusing interactions still need observation. | Run the [consent-based study](understand-verify/study/README.md) with five participants in each group. |
| [Notebook and editor handoff](understand-verify/MEMORY.md) | Keyboard and screen-reader usability need participant feedback. | Check whether another developer can reopen the intended selection without coaching. |

The fork also needs agreement with the original maintainer on project direction and ownership. See [external acceptance](understand-verify/HANDOFF.md#external-acceptance).

[Open issues](https://github.com/hassanraza-ai/repowalk/issues) · [Open pull requests](https://github.com/hassanraza-ai/repowalk/pulls) · [Architecture](architecture.md) · [Downloads](../README.md#downloads)
