# Field verification at 5d2d4d8c

[Hosted jobs](https://github.com/hassanraza-ai/repowalk/actions/runs/52905558231) · [Source](https://github.com/hassanraza-ai/repowalk/tree/5d2d4d8caea28ce166a1c4d1c2e0899f7834b661) · [Raw samples](samples.json) · [Previous baseline](../0b44fe4f/README.md)

Seven of ten labeled definitions passed the strict test. Two fell outside the first 20 hits. One snapshot failed to index. The [pins](../../targets.json) and top-20 scoring are unchanged. Both field jobs failed their acceptance checks. The scale job passed.

## Search and indexing

- React `useState` moved from missing in the previous top 20 to fourth on all three searches.
- FastAPI `read_items` was 31st of 289 and Prometheus `Run` was 43rd of 764 in separate expanded searches. Both labeled definitions were indexed. Explore path hints for repeated names. Keep the original unqualified probes to measure regressions.
- Next.js `learn` aborted with signal 6 after reporting a failed allocation at 96.854 s, with peak RSS of 10,393,264 KiB. This job used AMD EPYC 9V74 80-Core Processor and a 10 GiB virtual memory ceiling per process. No rank was recorded. Profile memory by indexing stage before changing limits. This evidence does not establish the cause of earlier runner shutdowns.

repowalk 2.1.0-preview.6 release build on Linux x86-64, Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Cold learn is one fresh index. Warm learn and find show medians of three launches each. Peak learn is maximum resident memory across cold and warm runs. Dashes denote absent results. Expanded probes are excluded from scores and timings.

| Project | Indexed files | Symbols | Cold learn ms | Warm learn ms | Find ms | Peak learn MiB | Ranks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| hassanraza-ai/repowalk | 536 | 3088 | 2578.719 | 161.831 | 70.16 | 71.2 | 2, 2, 2 |
| pallets/flask | 229 | 1575 | 443.744 | 40.168 | 13.19 | 24.0 | 1, 1, 1 |
| expressjs/express | 225 | 231 | 521.871 | 44.342 | 14.07 | 28.7 | 1, 1, 1 |
| fastapi/fastapi | 2297 | 4350 | 1898.319 | 169.214 | 69.149 | 59.1 | –, –, – |
| BurntSushi/ripgrep | 204 | 3632 | 1487.621 | 64.195 | 24.989 | 45.1 | 1, 1, 1 |
| django/django | 5438 | 40344 | 33380.537 | 6464.726 | 379.219 | 6019.2 | 2, 2, 2 |
| react/react | 2389 | 16288 | 16964.076 | 726.042 | 175.645 | 386.1 | 4, 4, 4 |
| excalidraw/excalidraw | 641 | 2066 | 3982.865 | 146.309 | 36.64 | 72.4 | 1, 1, 1 |
| prometheus/prometheus | 1225 | 8811 | 17894.282 | 4730.759 | 116.569 | 6469.7 | –, –, – |
| vercel/next.js | — | — | — | — | — | — | error |

## Synthetic Python trees

AMD EPYC 7763 64-Core Processor. Five probes per size. All 20 exact references resolved. Runner models differ across runs, so timing differences alone cannot establish a speedup.

| Lines | Cold learn ms | Learn peak MiB | Find median ms | Refs median ms |
| ---: | ---: | ---: | ---: | ---: |
| 10000 | 218.812 | 19.6 | 5.953 | 25.646 |
| 100000 | 1969.767 | 68.8 | 36.585 | 231.688 |
| 1000000 | 20108.049 | 573.0 | 345.373 | 2362.201 |
| 5000000 | 102752.993 | 2812.2 | 1727.409 | 12229.101 |
