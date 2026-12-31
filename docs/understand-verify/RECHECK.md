# Independent Linux acceptance checks

[Raw report](acceptance-linux.json) · [CLI sources at 7983b28](https://github.com/hassanraza-ai/repowalk/tree/7983b28) · [Hosted comparison](../../benchmarks/field/results/afff7c96/README.md) · [Earlier attempts](FIELD-RESULTS.md)

All ten pinned projects retained the hosted file counts, symbol counts and ranks. All 30 unqualified searches located the exact definition in the first 20 results. Next.js completed under a 4 GiB per-process virtual address limit, including all three warm learns. This addresses the earlier allocation failure. An independent [line test](../../benchmarks/locations/README.md) covers the newer CLI.

The search checkpoint used a locked release build with Rust 1.96.0 on Linux x86-64, AMD EPYC 9V74, five visible CPUs, a four-CPU quota and 16 GiB of container memory. The binary had SHA-256 `6e143c80dd17addc60d8c0efaa30cf19366ce61b78a9c88c6d892faf05ef73c1`. Compilations and desktop tests ran concurrently. Read timings as observations under load. They include process startup and disk access. Warm columns are medians of three runs. Peak is the highest resident size among the cold and warm learns. The virtual limit is separate from resident memory.

| Project | Files | Symbols | Rank | Cold learn ms | Warm learn ms | Warm find ms | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| hassanraza-ai/repowalk | 536 | 3,088 | 2 | 7138.0 | 444.7 | 103.2 | 73.4 |
| pallets/flask | 229 | 1,575 | 1 | 1338.1 | 70.4 | 30.2 | 23.2 |
| expressjs/express | 225 | 231 | 1 | 936.2 | 255.9 | 48.0 | 28.3 |
| fastapi/fastapi | 2,297 | 4,350 | 8 | 4270.6 | 420.2 | 184.6 | 58.6 |
| BurntSushi/ripgrep | 204 | 3,632 | 1 | 4206.4 | 172.1 | 66.5 | 44.2 |
| django/django | 5,438 | 40,344 | 2 | 40541.1 | 3411.4 | 733.0 | 567.4 |
| react/react | 2,389 | 16,288 | 4 | 16971.3 | 2041.1 | 363.0 | 385.4 |
| vercel/next.js | 15,114 | 57,938 | 7 | 295634.9 | 32179.0 | 3610.5 | 2549.8 |
| excalidraw/excalidraw | 641 | 2,066 | 1 | 5894.3 | 421.6 | 87.9 | 73.2 |
| prometheus/prometheus | 1,225 | 8,811 | 16 | 15644.4 | 690.3 | 229.2 | 192.9 |

## Reproduce and audit

Use local clones containing the [exact pins](../../benchmarks/field/targets.json). The runner materializes regular files without executing the projects. From the corresponding source checkout run the following.

```sh
cargo build --locked --release -p repowalk-cli
(
  ulimit -v 4194304
  python3 -I -B benchmarks/field/run.py /path/to/clones --cli target/release/repowalk --repeat 3 --progress-json > /tmp/repowalk-field.json
)
```

From the latest roadmap checkout, audit either the new file or the two recorded runs.

```sh
cd docs/understand-verify
python3 -I -B verify_acceptance.py field-revision9.json acceptance-linux.json
```

The audit compares the section 19 headings and 47 requirement names in order, verifies local evidence paths, checks pins and snapshot sizes, compares ranks and counts to the hosted baseline and recomputes medians and nearest-rank p95 values. It cannot establish participant outcomes or reproduce memory peaks from the timing samples. A stable top-20 rank tests one known question per project. It does not guarantee the first result is correct. The read-only MCP adapter has its own 128 MiB snapshot limit and will refuse the full Next.js index.

## Desktop navigation at four sizes

The [indexed desktop probe](../../crates/gui/src/desktop_scale_probe.rs) opened five files per size, made 100 line jumps and checked 100 definition previews against source in a headless desktop. The shell and reader as of c09702c plus the [file tree change](https://github.com/hassanraza-ai/repowalk/commit/fb291b488a44e896eb6cc2c45f182188b95767e1) passed all 400 jumps and 400 previews. The graph focus correction in that commit came after the timing run. It is separate from this Code probe.

| Lines | Files | Open median ms | Slowest open ms | Line jump p95 ms | Peek p95 ms |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 10 | 61.2 | 708.7 | 54.8 | 26.3 |
| 100,000 | 100 | 44.9 | 255.0 | 51.9 | 38.4 |
| 1,000,000 | 1,000 | 76.0 | 285.1 | 45.4 | 65.4 |
| 5,000,000 | 5,000 | 88.0 | 346.1 | 46.4 | 46.9 |

These are unoptimized Linux test binaries with debug symbols disabled. The five-million-line probe reused a generated index from the earlier run. The other sizes built fresh indexes. All navigation timers start after indexing. Builds, tests and another scale run shared this machine, so timing varies. In particular, the slowest opens exceeded 100 ms at every size. The 10k and 100k p95 jumps exceeded the 50 ms target. This fixture has one flat directory of synthetic Python modules. It cannot establish native startup or 60 FPS on real hardware.

To reproduce, run `CARGO_PROFILE_DEV_DEBUG=0 cargo test --workspace --locked --no-run` and locate the printed repowalk_gui test binary. Run the following with its path.

```sh
for size in 10000 100000 1000000 5000000
do
  python3 -B benchmarks/field/desktop.py --test-bin "$GUI_TEST_BIN" --lines "$size"
done
```

The earlier million-line diagnostic spent 399.3 ms at p95 for jumps and 398.4 ms at p95 for previews. At five million lines the earlier diagnostic took 4,860.9 ms at p95 for jumps and 4,099.0 ms for previews after a fresh index. The million-line result prompted the file list change. The new tree caches file grouping per index and lays out only the visible file names with a one-row margin. The regression test uses a real wheel event and clicks the final name in a 250-file tree. These runs used different levels of concurrent load, so they cannot establish an isolated speedup.

A second unoptimized run at 1bd726b measured 54.9 and 58.8 ms p95 for 10k and 100k jumps. Both exceeded 50 ms again. The older five-million-line diagnostic was still using the machine.

## Optimized desktop recheck

The same Linux machine ran the locked release-profile test executable built with Rust 1.96.0. The build spanned the [restart change](https://github.com/hassanraza-ai/repowalk/commit/36a332952bba65b7ed647916d722a8cad4842036). Both new restart tests were present. Core compilation began before the subsequent search change. Follow the [release instructions](DESKTOP-SCALE.md#reproduce-on-linux) on a fixed checkout to compare. Each row used a fresh fixture, five opens, 100 checked jumps and 100 exact previews. Peak memory includes indexing.

| Lines | Index s | Open median ms | Slowest open ms | Jump p95 ms | Peek p95 ms | Peak KiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 0.184 | 10.21 | 118.11 | 7.44 | 4.51 | 27,120 |
| 100,000 | 0.613 | 25.15 | 176.78 | 4.25 | 4.75 | 36,348 |
| 1,000,000 | 7.151 | 13.86 | 27.49 | 7.37 | 20.95 | 183,520 |
| 5,000,000 | 27.858 | 30.14 | 55.31 | 4.80 | 33.74 | 871,964 |

Warm jumps and previews stayed inside the proposed budgets at p95. The first two sizes each had at least one open beyond 100 ms. A separate serial run of the [restart probes](../../crates/gui/src/session_resume_probe.rs) restored Modules in 51.6 ms and the active code selection in 37.6 ms. These are single observations using the small sample project and in-memory eframe storage. The clock includes background indexing and one extra frame after the index appears. It excludes OS process startup, window management and GPU presentation.

The same optimized executable ran the two optional frame tests serially. On a disposable export of 487ebd1, Atlas opened a 536-file project and followed 100 tour stops. Navigation took 1.19 ms median and 3.04 ms at p95. On the 24,000-line cross-file fixture, the first frame took 11.71 ms, the target was ready after 89.49 ms, and 100 jumps and 100 definition previews took 3.52 and 3.64 ms at p95. The [other Linux runs](DESKTOP-SCALE.md#cross-file-check) show variation in target readiness.
