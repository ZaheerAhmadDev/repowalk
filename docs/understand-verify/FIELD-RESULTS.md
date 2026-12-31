# Linux full-project checks

This is a separate run from the [hosted three-repeat baseline and scale checks](../../benchmarks/field/results/0b44fe4f/README.md). A pass requires the original definition ID, path and line within the first 20 results at the same rank on every query, plus stable file and symbol counts on re-learning. Each project has one labeled question. An explicit file filter gives the tool extra information and never counts toward this score.

The [20-repeat follow-up](#twenty-repeats-under-4-gib) matched all 200 expected ranks. The [revision 9 recheck](#revision-9-under-4-gib) passed all ten original questions under the tighter memory limit. Earlier failures below describe their respective binaries.

## Baseline with 20 repeats

[Raw samples](field-results.json) · [CLI and runner source](https://github.com/hassanraza-ai/repowalk/tree/038e7e01ff005d02892bfcb1296cdbb3b7f72b04) · Linux x86-64 · Rust 1.101.0 · release profile · version 2.1.0-preview.6

Run `python3 -I -B benchmarks/field/run.py /path/to/clones --cli ./target/release/repowalk --repeat 20` from the pinned source. The release binary used here had SHA-256 `41cc5cb6568c00b415940730f8e0fa1e9cfbefe535db557d7a7fa3ffae0deb48`. The driver materialized regular files from the ten pinned Git trees without running those projects. The machine reported an Intel Xeon Platinum 8573C with five logical CPUs visible, a quota of four CPUs, a 16 GiB memory limit and overlay storage. Power policy was unknown.

Each successful snapshot had one learn with no RepoWalk cache, followed by 20 warm learns and 20 warm searches. Filesystem caches may already have been warm. Times include process startup, cache checks and I/O. The p95 is the 19th ordered observation out of 20. Peak resident memory is the maximum across the measured processes. Other builds and tests shared the machine. Treat the times as observations under load, unsuitable for comparing releases or judging interactive latency.

Next.js was stopped manually during cold learn after 233 seconds. The process reached 16,295,008 KiB RSS and the container was within 50 KiB of its memory limit. The kernel had recorded no OOM kill. Its runner error records that interruption. No warm samples or search rank were collected for that project in this run.

| Project | Files | Symbols | Rank | Cold learn ms | Warm learn median ms | Warm learn p95 ms | Find median ms | Find p95 ms | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repowalk | 536 | 3,088 | Miss | 6216.9 | 533.0 | 686.1 | 146.6 | 283.9 | 122.3 |
| flask | 229 | 1,575 | 1 | 1141.3 | 144.2 | 219.2 | 28.3 | 46.4 | 34.4 |
| express | 225 | 231 | 1 | 1259.7 | 128.2 | 207.2 | 33.3 | 78.7 | 42.5 |
| fastapi | 2,297 | 4,350 | Miss | 4174.8 | 548.5 | 774.6 | 153.4 | 234.3 | 98.8 |
| ripgrep | 204 | 3,632 | 1 | 3968.9 | 231.4 | 419.3 | 59.6 | 126.5 | 62.9 |
| django | 5,438 | 40,344 | 6 | 110589.5 | 44847.0 | 68388.7 | 998.6 | 1822.2 | 9960.7 |
| react | 2,389 | 14,255 | Miss | 45373.6 | 3707.7 | 5361.0 | 652.1 | 1104.4 | 690.0 |
| next.js | — | — | Interrupted | — | — | — | — | — | — |
| excalidraw | 641 | 2,066 | 1 | 9172.7 | 727.6 | 1385.0 | 82.1 | 139.2 | 128.4 |
| prometheus | 1,225 | 8,811 | Miss | 78858.2 | 80510.9 | 160541.2 | 347.0 | 809.2 | 10074.2 |

Five passed, four missed and one was interrupted. All nine completed projects reported stable counts. The runner correctly exited nonzero.

## Recheck on a later source build

[Raw recheck](field-recheck.json) · [Pinned CLI and runner](https://github.com/hassanraza-ai/repowalk/tree/fa502248be1f468cf8cf6be3874160d12d8c3736)

The recheck includes whole-name ranking, typed script indexing, buffered analysis writes, warm cache reuse and bounded script previews. It predates the separate script variable lookup optimization. The release binary had SHA-256 `5312bd1c5673beb1ddadaac336a419bc379b914c6b211f06fd88bfca84b31d2a`. On Linux, use the same invocation with `--repeat 3 --progress-json` in a shell with `ulimit -v 4194304`. This caps virtual address space at 4 GiB per process, distinct from the resident memory measurement. The lower cap protects concurrent work. This is a functional recheck under a different resource limit. Timings include contention and differ in sample count.

The expanded query runs only for misses and cannot turn one into a pass. All queries in this table are unscoped. See [searching a known file](SEARCH.md) for a separate workflow and [cache writes](CACHE-WRITE.md) for isolated checks.

| Project | Rank | Expanded rank if missed | Cold learn ms | Warm learn median ms | Find median ms | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| repowalk | 2 | — | 9145.9 | 400.1 | 180.8 | 68.2 |
| flask | 1 | — | 1090.7 | 197.5 | 25.4 | 24.2 |
| express | 1 | — | 1143.3 | 92.8 | 39.6 | 28.5 |
| fastapi | Miss | 31 | 3796.1 | 847.4 | 491.4 | 58.4 |
| ripgrep | 1 | — | 4262.1 | 394.7 | 137.9 | 44.3 |
| django | 2 | — | 53780.9 | 4366.7 | 666.3 | 664.3 |
| react | 4 | — | 19486.4 | 3105.5 | 961.0 | 384.7 |
| next.js | Error | — | — | — | — | — |
| excalidraw | 1 | — | 5074.5 | 537.2 | 177.2 | 73.0 |
| prometheus | Miss | 43 | 21921.5 | 2800.5 | 209.2 | 388.3 |

Seven passed, two missed and one failed. All nine completed projects reported stable counts. Next.js aborted on an allocation under the 4 GiB limit after 679.26 seconds at 3,864,336 KiB peak RSS. The runner again exited nonzero.

## Independent comparison

The [hosted revision 8 check](../../benchmarks/field/results/8936418e/README.md) completed all ten indexes under a 10 GiB process limit for Next.js. That project peaked at 4.34 GiB cold and 6.60 GiB warm. The two remaining unqualified misses in that run were FastAPI and Prometheus. Both projects also missed in our 4 GiB recheck. See [the separate lookup check](SEARCH.md#whole-project-lookup-check) for the distinction between search and full analysis.

## Revision 9 under 4 GiB

[Raw observations](field-revision9.json) · [Pinned source](https://github.com/hassanraza-ai/repowalk/tree/cfdd571dcd22eac627a4f84ccfb35cd9c78d53c5) · [Independent hosted measurements](../../benchmarks/field/results/d7599860/README.md)

The same Linux machine and toolchain ran a locked release build on all ten unchanged trees. The CLI had SHA-256 `d901b43efaf46c5e45a38b72e4dde363743788925d56f1e4fb4a625da87aa5fe`. Set the per-process address-space limit in KiB before launching the driver.

```sh
cargo build --locked --release -p repowalk-cli
(
  ulimit -c 0
  ulimit -v 4194304
  python3 -I -B benchmarks/field/run.py /path/to/clones --cli ./target/release/repowalk --repeat 3 --progress-json
)
```

All ten cold learns completed. Each project retained its file and symbol counts across three warm learns. All 30 unscoped lookups matched the intended declaration in the first 20. File counts, symbol counts and ranks agreed with the [hosted run](https://github.com/hassanraza-ai/repowalk/actions/runs/52910233506). Each peak below is resident memory for learn. Cache size is on disk. Times include CLI startup and filesystem access on a shared machine with concurrent builds.

| Project | Rank | Cold learn ms | Warm learn median ms | Find median ms | Cold peak MiB | Warm peak MiB | Cache MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repowalk | 2 | 4842.5 | 408.9 | 125.7 | 71.6 | 68.7 | 26.4 |
| flask | 1 | 819.0 | 90.5 | 21.6 | 23.2 | 20.6 | 6.5 |
| express | 1 | 565.3 | 105.4 | 28.8 | 28.6 | 24.3 | 7.9 |
| fastapi | 8 | 5464.0 | 349.5 | 127.1 | 58.3 | 53.3 | 21.8 |
| ripgrep | 1 | 2492.9 | 206.9 | 129.9 | 44.6 | 30.8 | 11.4 |
| django | 2 | 51103.7 | 6029.0 | 743.0 | 467.5 | 567.6 | 263.4 |
| react | 4 | 17572.5 | 2975.3 | 553.2 | 312.5 | 385.4 | 184.2 |
| next.js | 7 | 173486.9 | 18741.9 | 3507.1 | 2572.9 | 1944.3 | 1634.9 |
| excalidraw | 1 | 6748.4 | 317.6 | 62.5 | 73.5 | 69.0 | 27.9 |
| prometheus | 16 | 24536.4 | 1027.6 | 458.3 | 192.6 | 164.6 | 76.1 |

## Twenty repeats under 4 GiB

[Raw observations](field-repeat.json) · [Frozen source at 9dc4298](https://github.com/hassanraza-ai/repowalk/tree/9dc4298bb9153f660a8af32bbc5f07d886202a22) · [Hosted reference](../../benchmarks/field/results/afff7c96/README.md)

On 2026-12-31 from 09:36:13 through 10:01:47 UTC, the locked Linux release CLI completed the revision 9 procedure above with `--repeat 20`. The executable had SHA-256 `776e40925a3859b4764d51220fb2f095ed7ebcbe6e7aa9536877c57fc97f6ead`. This revision includes search batching and precedes the subsequent ASCII scorer changes. The same four-CPU quota, Rust 1.101.0 and 4 GiB address-space limit applied. Other builds and desktop measurements ran concurrently.

All ten pinned trees passed. The original target ID, location and rank matched the hosted reference on all 200 unscoped searches. All 200 warm learns retained the cold file and symbol counts. Each p95 is the 19th ordered sample of 20. The two memory columns measure learn RSS. The CLI times include process startup and storage access. Next.js completed within the memory limit but its median warm learn still took 34.8 seconds on this host.

| Project | Rank | Cold learn ms | Warm median ms | Warm p95 ms | Find median ms | Find p95 ms | Cold peak MiB | Warm peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repowalk | 2 | 8703.9 | 478.9 | 613.0 | 170.2 | 300.3 | 68.6 | 68.8 |
| flask | 1 | 1834.5 | 159.4 | 396.5 | 69.6 | 256.8 | 24.2 | 20.7 |
| express | 1 | 1713.1 | 112.7 | 368.5 | 21.5 | 29.4 | 28.4 | 24.3 |
| fastapi | 8 | 5928.4 | 388.3 | 638.4 | 180.8 | 349.7 | 58.8 | 53.4 |
| ripgrep | 1 | 2266.3 | 157.0 | 368.9 | 75.7 | 131.3 | 46.6 | 30.9 |
| django | 2 | 81914.8 | 4058.2 | 6011.9 | 1418.3 | 1993.3 | 467.5 | 567.8 |
| react | 4 | 24399.8 | 1932.1 | 4464.8 | 336.4 | 616.9 | 312.8 | 385.6 |
| next.js | 7 | 230762.4 | 34761.3 | 46378.8 | 3590.4 | 9985.3 | 2573.8 | 1944.5 |
| excalidraw | 1 | 6758.5 | 623.5 | 1164.5 | 102.5 | 262.9 | 73.0 | 69.0 |
| prometheus | 16 | 35038.6 | 1569.1 | 2555.6 | 477.1 | 866.8 | 193.0 | 164.6 |

From the latest branch root, audit all three reports with the following command.

```sh
cd docs/understand-verify
python3 -I -B verify_acceptance.py field-revision9.json acceptance-linux.json field-repeat.json
```
