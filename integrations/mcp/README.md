# RepoWalk snapshot MCP server

Build the CLI from this branch and install Python 3.10 or later. Create a trusted local index separately, then configure the second command as the stdio server in your MCP client.

```sh
repowalk learn /absolute/project
repowalk serve --mcp /absolute/project
```

The root defaults to the current directory. Choose an absolute physical path when the client may start elsewhere. The CLI embeds the adapter and invokes Python in isolated mode without site hooks. It looks for `python3` on Unix and `python` on Windows. Use `--python /absolute/path/to/python` to select a trusted interpreter. The minimal CLI container has no Python runtime. The released Preview 6 CLI predates this launcher. For standalone use, run `python3 -I -B /absolute/path/to/server.py /absolute/project`.

The server speaks protocol 2025-06-18. Only connect clients authorized to receive project names, symbols, paths and graph metadata. Do not forward private project metadata to remote services without permission.

The process opens only the existing schema 1 index under that root at startup. It refuses a redirected cache path, another recorded root or an index larger than 128 MiB. Regenerate the index and restart after edits. Use a trusted checkout without concurrent cache changes. An index may contain inaccurate or misleading text.

Start with `get_repository_overview`, then `find_definition` with an exact `name`. Pass the resulting `id` to `get_source_evidence` for coordinates, `get_callers` for incoming calls, `get_execution_path` for one possible outgoing hop, or `find_related_tests` for direct callers with “test” in their path. Inspect confidence. The server skips unresolved endpoints and does not infer which paths ran. It never returns source excerpts, signatures or documentation.

Each response contains up to 25 matches. Input lines and serialized tool text are each capped at 64 KiB. No commands run on request. Feature and impact queries use the index. Traces and comparisons use only exports selected at startup.

Run `python3 -B test_server.py` from this directory for fixture tests.

## Cross-process check

After `cargo build --locked -p repowalk-cli`, run `python3 -I -B integrations/smoke.py target/debug/repowalk` from the checkout root. Linux GitHub Actions also invokes this script through the CLI integration suite. It generates a disposable Python project, runs the actual indexer and queries the adapter over stdio. The script compares index bytes after shutdown. In a Git checkout it also checks an empty PR comparison at HEAD, then submits a stale test report and expects rejection.

## Inspect impact and saved reports

Use `find_feature` with a case-insensitive `query` to find candidates by symbol or file substring. This does not establish feature membership. Use `get_change_impact` with a symbol `id` for incoming calls up to six hops away. Each result shows one shortest witness via the previous symbol. A name-only hop makes the whole witness name-only.

To add reports, run the following locally in the same checkout as the index. Keep exports private, especially the full review file which may contain source.

```sh
repowalk trace-value price --at shop.py:2 --json > ../price.json
repowalk review --base HEAD~1 --target HEAD --format json > ../review.json
repowalk serve --mcp "$PWD" --trace ../price.json --review ../review.json
```

Call `trace_value` with `name` set to `price` or `compare_revisions` with no arguments. No client may choose report paths. The operator can supply up to 25 trace files and one comparison, each at most 4 MiB. Only the first 100 line and guard numbers per trace are retained. Comparisons return commit IDs, paths, status and finding counts. Only load trusted exports from this project. A matching path does not verify the checkout or revision. Regenerate stale exports and restart.
