# Search rank comparison

From the repository root run `python3 -B benchmarks/search/run.py`. Fetch commit
`9dc4298` first if using a shallow checkout. This builds the core types and compiles both
scorers with Rust optimizations. It checks ordered targets, paths, lines and scores
for up to 20 matches against the same 250,000 synthetic declarations. The single
directory deliberately contains repeated names, case boundaries and Unicode.

One Linux run measured the following milliseconds. The old ranker ran first for each
query. These are individual observations without warmup or isolation. Treat the timing
as diagnostic, especially the slower accented query. The assertions check correctness.
For repeated measurements and real repositories see the [field results](../field/results/afff7c96/README.md).

| Query | 9dc4298 | Candidate |
| --- | ---: | ---: |
| r | 31.0 | 23.5 |
| read | 40.3 | 23.8 |
| run | 45.1 | 15.0 |
| ri | 47.2 | 32.0 |
| iT | 39.4 | 16.2 |
| _ | 25.8 | 14.5 |
| It_ | 38.2 | 26.6 |
| écr | 117.0 | 128.8 |
| missing | 36.9 | 25.0 |
