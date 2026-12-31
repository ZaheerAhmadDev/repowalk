# RepoWalk field results at 0b44fe4f

[Hosted run](https://github.com/hassanraza-ai/repowalk/actions/runs/52903800257) · [CLI source](https://github.com/hassanraza-ai/repowalk/tree/0b44fe4f23a00fd07d8c1aada844c2e297a9e034) · repowalk 2.1.0-preview.6 · Linux x86-64 release build

**Six passes, three search misses, one indexing error.** All nine completed indexes reported stable file and symbol counts. The strict workflow failed because three labeled locations never appeared in the first 20 hits and one project had no result. Each project has just one labeled definition.

## Pinned repositories

[Raw samples and source pins](field.json) · [Reproduction instructions](../../README.md)

The nine measured projects ran on AMD EPYC 9V45 96-Core Processor with 4 logical CPUs visible. Cold learn ran once on a fresh snapshot. Warm learn and find are medians of three process launches. Peak learn is the largest RSS across cold and warm indexing. A dash means no exact match in the first 20 results. With three samples the nearest-rank p95 in the JSON is the maximum.

| Project | Indexed files | Symbols | Cold learn ms | Warm learn ms | Find ms | Peak learn MiB | Ranks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hassanraza-ai/repowalk | 536 | 3088 | 1767.614 | 238.585 | 58.183 | 123.6 | 2, 2, 2 |
| pallets/flask | 229 | 1575 | 316.068 | 46.72 | 11.438 | 35.6 | 1, 1, 1 |
| expressjs/express | 225 | 231 | 374.176 | 54.325 | 13.024 | 43.4 | 1, 1, 1 |
| fastapi/fastapi | 2297 | 4350 | 1305.706 | 209.619 | 65.773 | 99.4 | –, –, – |
| BurntSushi/ripgrep | 204 | 3632 | 892.691 | 73.084 | 21.097 | 63.3 | 1, 1, 1 |
| django/django | 5438 | 40344 | 34893.206 | 23566.059 | 354.054 | 9421.7 | 2, 2, 2 |
| react/react | 2389 | 14255 | 11018.41 | 1504.682 | 202.451 | 691.5 | –, –, – |
| excalidraw/excalidraw | 641 | 2066 | 2464.923 | 241.938 | 32.877 | 128.9 | 1, 1, 1 |
| prometheus/prometheus | 1225 | 8811 | 21841 | 23574.197 | 100.611 | 10074.2 | –, –, – |
| vercel/next.js | — | — | — | — | — | — | error |

## Follow-up checks

- Inspect the indexed declarations and ranking for FastAPI `read_items`, React `useState` and Prometheus `Run`. The search results alone cannot distinguish missing definitions from low ranks.
- RepoWalk `go` passed at rank 2 here. Two earlier five-repeat runs ([first](https://github.com/hassanraza-ai/repowalk/actions/runs/52901969681), [second](https://github.com/hassanraza-ai/repowalk/actions/runs/52902731099)) logged a miss before runner shutdown. Their per-query ranks and counts were lost. Repeat on a fixed binary before drawing conclusions about stability.
- Next.js ran separately on AMD EPYC 9V74 80-Core Processor under a 10 GiB per-process virtual memory limit. The runner reported a learn error without a detailed cause. No timing or rank is available. Capture the subprocess exit status and peak memory on a larger machine before diagnosing this failure.
- Django and Prometheus both exceeded 9 GiB peak RSS during indexing. Profile those snapshots alongside the synthetic case. Prometheus warm indexing also exceeded its single cold sample.

## Synthetic Python trees

[Raw measurements and locations](scale.json) from the AMD EPYC 7763 runner. Each size has one cold learn and five distinct queries per command. MiB is peak process RSS for that command. Times include starting the CLI and reading its index.

| Lines | Cold learn ms | Learn MiB | Find median ms | Refs median ms | Refs MiB | Exact calls |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 245.755 | 25.6 | 6.191 | 38.125 | 20.7 | 5/5 |
| 100,000 | 2302.538 | 144.3 | 37.328 | 360.954 | 140.2 | 5/5 |
| 1,000,000 | 23296.945 | 1273.9 | 343.195 | 3770.406 | 1177.1 | 5/5 |
| 5,000,000 | 119099.879 | 6256.2 | 1724.669 | 20711.737 | 5857.9 | 5/5 |

All 20 generated definitions ranked first. Each resolved call landed at the expected file and line. The 5M-line median reference lookup took 20.71 seconds. Profile artifact loading and reference collection separately before attributing that delay to either step. These regular, uniquely named same-file calls do not measure ambiguous or cross-file resolution.
