# How to explore the connection graph

The Graph view shows call and import relationships. Node size reflects fan-in,
color identifies the module, and a ring marks entry points. Dashed edges marked
with a question mark indicate lower-confidence relationships.

## How to open it

- **CLI (works today, F14):** `repowalk graph [--format mermaid|dot|svg] [--scope
  call|types|modules|cfg] <repo>` renders one diagram to stdout. The default is
  `--format mermaid --scope call`.

  ```bash
  repowalk graph --format mermaid --scope call ./some-repo
  ```

  Captured on a copy of `fixtures/sample` (trimmed):

  ```
  flowchart LR
  %% repowalk call graph
  n_a_rs_6_de1c19e9("a_fn")
  n_a_fn_a2da7629("a_fn")
  n_b_rs_6_b447396e("b_fn")
  n_b_fn_4f47ada2("b_fn")
  n_helper_21d3cc2d("helper")
  n_main_ea90e208("main")
  n_model_rs_10_e897cfe2("new")
  n_new_28999611("new")
  n_rename_81f2b7d3("rename")
  n_run_2acd4eca("run")
  n_step_one_c3593b34("step_one")
  n_to_string_069d491c("to_string")
  n_tool_py_e0e62fc8("tool.py")
  ```

  `--format dot` gives Graphviz source (`digraph repowalk { … }`), `--format svg`
  a standalone `<svg …>`. `--symbol` is rejected outside `--scope cfg` (exit 1).

## Explore in the desktop app

1. Launch `repowalk-gui ./some-repo` and open **Graph**. Use **Force** to
   inspect hubs and **Layered** to follow the direction of calls and imports.
2. Use **Browse folders** to narrow the graph one directory at a time. In
   Layered, you can also open a collapsed module by clicking its cluster.
   Either action fits the camera to the scoped graph.
3. Select an ancestor in the breadcrumb to zoom back out. The repository name
   restores the whole repository scope. Path, language, confidence, symbol
   kind, and edge filters still apply.

Open the **Search** sidebar with `/`. Use **Regex (.*)** to match a symbol
name or file path, then double-click a result to center it in the graph. The
requested node has priority when the graph reaches its 400-node cap. If the
current filters exclude it, the status bar tells you. Right-click a symbol
result and select **Find call sites** to see the resolved and name-only groups.
