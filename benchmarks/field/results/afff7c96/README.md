# Search performance at afff7c96

[Hosted run](https://github.com/hassanraza-ai/repowalk/actions/runs/52911384348) · [Source](https://github.com/hassanraza-ai/repowalk/tree/afff7c96d3802bcd81fc213a7ce5b2d9a7495e5a) · [Baseline](../d7599860/README.md) · [Samples](samples.json)

All ten unqualified field searches retained their baseline ranks in three runs each. The five synthetic queries returned identical ordered targets, paths, lines and scores across both builds. The new search computes subsequence bonuses while scanning, retains a candidate per exact-match directory plus batches of top results, and copies strings only for returned hits. Equal scores and IDs retain traversal order.

## Resident search on 500,000 symbols

Both versions ran on the same Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz runner with 5,000 generated files. The release example warms each query once and times 21 calls with a limit of 20. The baseline ran first. The comparison checks complete result equality before reporting timing. The samples file stores one copy of each shared result list.

| Query | Scope | Old median ms | New median ms | Old p95 ms | New p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| `n` | global | 241.445 | 39.353 | 243.971 | 39.69 |
| `normalize` | global | 308.662 | 49.045 | 311.102 | 50.007 |
| `normalize_4999_99` | global | 128.233 | 36.21 | 129.047 | 36.387 |
| `normalize` | last file | 8.954 | 9.11 | 9.182 | 9.317 |
| `absent` | global | 117.145 | 38.808 | 118.358 | 38.932 |

Peak process RSS, including the generated index, fell from 281,580 to 155,488 KiB (44.8%). All four global medians decreased. The scoped median rose by 0.156 ms. These results cover one runner and one synthetic distribution. The example excludes CLI startup and rendering. Run `cargo run --locked --release -p repowalk-core --example search_latency` on each revision to reproduce the timings.

## Pinned projects

repowalk 2.1.0-preview.6 release, Linux x86-64. INTEL(R) XEON(R) PLATINUM 8573C for nine projects and AMD EPYC 9V74 80-Core Processor for Next.js with the unchanged 10 GiB virtual limit. One cold index per project, then medians of three warm learns and three CLI searches. Peak learn includes both cold and warm samples.

| Project | Indexed files | Symbols | Cold learn ms | Warm learn ms | Find ms | Peak learn MiB | Ranks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hassanraza-ai/repowalk | 536 | 3088 | 2334.664 | 141.908 | 59.948 | 72.8 | 2, 2, 2 |
| pallets/flask | 229 | 1575 | 406.654 | 35.155 | 10.696 | 24.2 | 1, 1, 1 |
| expressjs/express | 225 | 231 | 340.553 | 38.51 | 11.611 | 29.1 | 1, 1, 1 |
| fastapi/fastapi | 2297 | 4350 | 1676.873 | 150.446 | 59.6 | 59.4 | 8, 8, 8 |
| BurntSushi/ripgrep | 204 | 3632 | 1327.449 | 55.848 | 20.692 | 45.2 | 1, 1, 1 |
| django/django | 5438 | 40344 | 21209.631 | 1178.162 | 332.024 | 568.5 | 2, 2, 2 |
| react/react | 2389 | 16288 | 8407.132 | 659.248 | 150.816 | 386.1 | 4, 4, 4 |
| excalidraw/excalidraw | 641 | 2066 | 1315.016 | 126.773 | 30.501 | 73.9 | 1, 1, 1 |
| prometheus/prometheus | 1225 | 8811 | 5657.926 | 301.39 | 103.101 | 194.4 | 16, 16, 16 |
| vercel/next.js | 15114 | 57938 | 72824.286 | 7420.287 | 972.186 | 2574.3 | 7, 7, 7 |

## Source sizes

All 20 same-file reference probes resolved correctly. Each size has one cold learn and five distinct queries per command. CLI measurements include startup and disk access.

| Lines | Cold learn ms | Find median ms | Refs median ms |
| ---: | ---: | ---: | ---: |
| 10000 | 213.665 | 4.681 | 18.991 |
| 100000 | 2040.273 | 27.519 | 169.21 |
| 1000000 | 20271.168 | 249.48 | 2026.079 |
| 5000000 | 102054.455 | 1245.271 | 10199.749 |
