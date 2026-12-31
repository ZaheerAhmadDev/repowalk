---
name: search-landmarks
description: Use when a pinned search landmark misses its expected result or the top hits contain many identical names.
---

Keep the pinned commit, query, line and original benchmark unchanged. Run the release binary on a fresh snapshot. Count a pass only for an exact definition ID at the expected file and line within the specified limit. Preserve the first run when fixing code.

For a miss, run a separate diagnostic with a larger limit and compare hit targets with the stored symbols. Check three cases.

1. A longer prefix beats a full name. Test the core scorer with a synthetic corpus where documentation and path both match. Preserve deterministic ordering for equal scores.
2. Many exact declarations share the name. Report the unscoped rank and test a file-scoped lookup separately. Avoid building an expected file preference into general ranking.
3. The symbol is absent. Inspect the pinned declaration and parser output. For typed script functions, check whether a type parameter replaced the name. Retest against both a new index and an older cached index. Change internal cache producer keys when extraction changes and keep the public artifact schema stable.

Run the search and pipeline tests, then check the real CLI. A correct source-line lookup is a different measurement from warm search latency, or from a user explaining the behavior.
