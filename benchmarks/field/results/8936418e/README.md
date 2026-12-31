# Field verification at 8936418e

[Hosted run](https://github.com/hassanraza-ai/repowalk/actions/runs/52907412836) · [Source](https://github.com/hassanraza-ai/repowalk/tree/8936418e842e083af86db51250e07def3f759a49) · [Raw measurements](samples.json) · [Previous run](../5d2d4d8c/README.md)

All ten pinned projects completed indexing and three warm refreshes. Eight passed the top-20 search check. The overall workflow remains red because FastAPI and Prometheus still miss their labeled locations.

## Next.js now fits the same budget

The [revision 7 probe](../5d2d4d8c/README.md) failed to allocate memory on the same snapshot. With revision 8, cold learn took 208.37 seconds and peaked at 4.34 GiB RSS. Median warm refresh took 7.99 seconds with a higher peak of 6.60 GiB. The on-disk cache occupied 3.30 GiB. The same 10 GiB per-process virtual memory ceiling applied. All three lookups placed the target seventh.

The branch now bounds JS and TS reference previews on long lines. The comparison spans multiple commits and runner instances, so it cannot isolate the effect of that change.

## Project measurements

repowalk 2.1.0-preview.6 release build on Linux x86-64. AMD EPYC 7763 64-Core Processor for nine projects, AMD EPYC 9V74 80-Core Processor for Next.js. One cold index per snapshot, then three warm learns and three searches. Warm times are medians. Peak learn is the larger of cold and warm RSS. Dashes denote missing top-20 results.

| Project | Indexed files | Symbols | Cold learn ms | Warm learn ms | Find ms | Peak learn MiB | Ranks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hassanraza-ai/repowalk | 536 | 3088 | 2944.648 | 197.89 | 92.816 | 70.9 | 2, 2, 2 |
| pallets/flask | 229 | 1575 | 518.575 | 49.06 | 16.32 | 24.0 | 1, 1, 1 |
| expressjs/express | 225 | 231 | 427.601 | 56 | 18.184 | 29.1 | 1, 1, 1 |
| fastapi/fastapi | 2297 | 4350 | 2116.43 | 218.722 | 88.928 | 59.3 | –, –, – |
| BurntSushi/ripgrep | 204 | 3632 | 1659.835 | 77.977 | 29.71 | 45.0 | 1, 1, 1 |
| django/django | 5438 | 40344 | 27464.168 | 1779.281 | 489.525 | 665.9 | 2, 2, 2 |
| react/react | 2389 | 16288 | 10238.047 | 918.742 | 230.149 | 386.3 | 4, 4, 4 |
| excalidraw/excalidraw | 641 | 2066 | 1585.322 | 183.411 | 45.519 | 73.7 | 1, 1, 1 |
| prometheus/prometheus | 1225 | 8811 | 8852.022 | 649.417 | 147.427 | 389.7 | –, –, – |
| vercel/next.js | 15114 | 57938 | 208365.592 | 7985.839 | 982.848 | 6762.3 | 7, 7, 7 |

| Project | Cold peak MiB | Warm peak MiB | Cold cache MiB |
| --- | ---: | ---: | ---: |
| hassanraza-ai/repowalk | 70.9 | 69.6 | 26.4 |
| pallets/flask | 24.0 | 21.5 | 6.5 |
| expressjs/express | 29.1 | 25.1 | 7.9 |
| fastapi/fastapi | 59.3 | 54.0 | 21.8 |
| BurntSushi/ripgrep | 45.0 | 31.7 | 11.4 |
| django/django | 521.8 | 665.9 | 312.8 |
| react/react | 314.4 | 386.3 | 184.2 |
| excalidraw/excalidraw | 73.7 | 69.7 | 27.9 |
| prometheus/prometheus | 332.2 | 389.7 | 189.3 |
| vercel/next.js | 4449.0 | 6762.3 | 3375.5 |

The separate expanded query found FastAPI `read_items` at 31 and Prometheus `Run` at 43. Keep these unqualified queries as regression cases. A path-qualified search would measure a different task.

## Synthetic trees

Intel(R) Xeon(R) 6973P-C. All 20 labeled same-file calls resolved. Each size has five distinct navigation probes.

| Lines | Cold learn ms | Find median ms | Refs median ms |
| ---: | ---: | ---: | ---: |
| 10000 | 158.827 | 4.054 | 15.466 |
| 100000 | 1541.415 | 22.916 | 134.843 |
| 1000000 | 15793.11 | 209.459 | 1286.883 |
| 5000000 | 80088.347 | 1032.313 | 6459.555 |
