# All ten pinned definitions found

[Hosted verification](https://github.com/hassanraza-ai/repowalk/actions/runs/52910233506) · [Source](https://github.com/hassanraza-ai/repowalk/tree/d7599860293a36773314e4005c2afcc1223079b1) · [Samples and ordered results](samples.json) · [Earlier measurements](../8936418e/README.md)

The ten original unqualified queries passed with stable file and symbol counts. FastAPI `read_items` moved from 31 to 8 and Prometheus `Run` moved from 43 to 16. Search now gives one exact spelling per directory a small bonus. These checks exercise one labeled location per project and cannot establish overall retrieval accuracy.

## Project measurements

Linux x86-64, repowalk 2.1.0-preview.6 release build. AMD EPYC 7763 64-Core Processor for nine projects and AMD EPYC 9V45 96-Core Processor for Next.js under the original 10 GiB virtual memory cap. Each cold learn ran once. Warm learn and find show medians of three CLI launches. Peak learn is the greatest RSS over the cold and warm runs.

| Project | Indexed files | Symbols | Cold learn ms | Warm learn ms | Find ms | Peak learn MiB | Ranks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hassanraza-ai/repowalk | 536 | 3088 | 3005.182 | 204.534 | 96.725 | 71.3 | 2, 2, 2 |
| pallets/flask | 229 | 1575 | 561.684 | 51.556 | 16.483 | 24.3 | 1, 1, 1 |
| expressjs/express | 225 | 231 | 425.257 | 57.64 | 18.623 | 29.1 | 1, 1, 1 |
| fastapi/fastapi | 2297 | 4350 | 2138.779 | 225.196 | 92.345 | 59.2 | 8, 8, 8 |
| BurntSushi/ripgrep | 204 | 3632 | 1680.005 | 79.884 | 30.393 | 45.1 | 1, 1, 1 |
| django/django | 5438 | 40344 | 27556.637 | 1752.612 | 504.522 | 568.8 | 2, 2, 2 |
| react/react | 2389 | 16288 | 10382.229 | 963.186 | 237.888 | 386.4 | 4, 4, 4 |
| excalidraw/excalidraw | 641 | 2066 | 1658.447 | 192.176 | 47.459 | 73.8 | 1, 1, 1 |
| prometheus/prometheus | 1225 | 8811 | 7011.434 | 437.126 | 152.389 | 194.6 | 16, 16, 16 |
| vercel/next.js | 15114 | 57938 | 54672.087 | 5099.268 | 780.965 | 2574.7 | 7, 7, 7 |

## Search on an index already in memory

Run `cargo run --locked --release -p repowalk-core --example search_latency`. This builds 500,000 symbols in 5,000 synthetic files and measures the search function on Intel(R) Xeon(R) 6975P-C. Each query gets one initial call and 21 timed calls. Every timed call returned the same IDs and scores in the same order. p95 uses nearest rank. These times exclude CLI startup, index loading and GUI rendering.

| Query | Scope | Returned | Median ms | p95 ms |
| --- | --- | ---: | ---: | ---: |
| `n` | all files | 20 | 178.9 | 181.774 |
| `normalize` | all files | 20 | 223.507 | 229.14 |
| `normalize_4999_99` | all files | 1 | 86.577 | 87.329 |
| `normalize` | last file | 20 | 4.028 | 5.009 |
| `absent` | all files | 0 | 78.207 | 78.627 |

## Synthetic trees

Each size has five different definition and reference probes. All 20 exact calls resolved. These measurements include CLI startup and disk access.

| Lines | Cold learn ms | Find median ms | Refs median ms |
| ---: | ---: | ---: | ---: |
| 10000 | 163.362 | 3.438 | 13.77 |
| 100000 | 1531.3 | 21.977 | 127.977 |
| 1000000 | 15688.877 | 205.402 | 1600.282 |
| 5000000 | 80473.056 | 1025.644 | 7983.699 |
