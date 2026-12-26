---
name: repowalk-scale
description: Use when measuring cold and warm learn performance or changing shared import and module resolution.
---

Build a locked release CLI and keep a copy before the edit. Run
`python3 scripts/bench_scale.py --binary <copy> --timeout 60` for each
version on the same machine. Run one benchmark at a time with other jobs
idle for comparisons. Report cold and warm separately, include the peak
resident memory and identify timeouts. Warm samples must reanalyze zero
files. A disconnected generated folder will miss import resolution costs.

Compare a real project in one temporary path, moving only the disposable
cache aside between runs. Compare index JSON with only indexed_at removed
and compare analysis bytes. Test direct hits before suffix matches, multiple
distinct matches, duplicate candidates, missing endpoints, cycles and
non-ASCII paths. Preserve the public module builder for raw indexes.

Measure GUI preparation, adoption and interaction separately. CLI timing
alone cannot establish responsiveness.
