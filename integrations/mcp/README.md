# RepoWalk snapshot MCP server

Use Python 3.10 or later. Run `repowalk learn /absolute/project` separately to create a trusted local index. Configure a local MCP client for stdio with the executable `python3` and arguments `-I`, `-B`, the absolute path to `server.py`, and the absolute project root. The server speaks protocol 2025-06-18. Only connect clients authorized to receive project names, symbols, paths and graph metadata. Do not forward private project metadata to remote services without permission.

The process opens only the existing schema 1 index under that root at startup. It refuses a redirected cache path, another recorded root or an index larger than 128 MiB. Regenerate the index and restart after edits. Use a trusted checkout without concurrent cache changes. An index may contain inaccurate or misleading text.

Start with `get_repository_overview`, then `find_definition` with an exact `name`. Pass the resulting `id` to `get_source_evidence` for coordinates, `get_callers` for incoming calls, `get_execution_path` for one possible outgoing hop, or `find_related_tests` for direct callers with “test” in their path. Inspect confidence. The server skips unresolved endpoints and does not infer which paths ran. It never returns source excerpts, signatures or documentation.

Each response contains up to 25 matches. Input lines and serialized tool text are each capped at 64 KiB. No commands run on request. Feature search, value traces, impact and revision comparisons remain outside this adapter.

Run `python3 -B test_server.py` from this directory for fixture tests.

## Cross-process check

After `cargo build --locked -p repowalk-cli`, run `python3 -I -B integrations/smoke.py target/debug/repowalk` from the checkout root. Linux GitHub Actions also invokes this script through the CLI integration suite. It generates a disposable Python project, runs the actual indexer and queries the adapter over stdio. The script compares index bytes after shutdown. In a Git checkout it also checks an empty PR comparison at HEAD, then submits a stale test report and expects rejection.
