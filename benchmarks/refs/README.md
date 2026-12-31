# In-memory reference collection

Run `sh benchmarks/refs/run.sh` from a checkout with 8872bc8 in history. The probe compiles the two reference modules with optimizations against the same analysis types. It creates 250,000 function IDs and 250,000 resolved calls in memory, queries one symbol three times per version and asserts the resolved and name-only halves agree. The fixture has one matching call. It isolates the cost of building unrelated declaration maps. It does not time Git, cache reads, indexing, rendering or CLI startup.

Local Linux measurements, baseline followed by candidate on each iteration, with shared machine load. Timings are observations, not thresholds.

```text
old 246.792756ms new 74.144629ms
old 791.670648ms new 8.719543ms
old 328.816731ms new 9.25224ms
```
