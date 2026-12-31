# Code navigation at four project sizes

[First build at 603ceec](https://github.com/hassanraza-ai/repowalk/tree/603ceecc61ece69140ccdb7e59412049e22a2f11) · [Second build at 0faae70](https://github.com/hassanraza-ai/repowalk/tree/0faae70286a567ae0ddca4aed3fd961ff01ac52e) · [Scale generator](../../benchmarks/field/scale.py) · [Desktop driver](../../benchmarks/field/desktop.py) · [Rust assertions](../../crates/gui/src/desktop_scale_probe.rs)

Each run writes a fresh Python project from the same generator as the [CLI scale checks](../../benchmarks/field/results/afff7c96/README.md). The probe verifies 1,000 lines per file and the expected total of 100 declarations times the module count. The app uses the resulting resident index with the outer sidebar hidden. The Code file list remains visible. Full analysis, startup and GPU presentation are outside the navigation timers.

At each size, the 1280 × 800 headless shell opens five different files across the index. Open measures the navigation request through one app frame. The probe checks the path and initial line. It then performs 20 line jumps in each file. Every selection must land on the intended assignment to `total`. To time definition previews separately, the probe positions the anchor on the callee and steps one frame. It clicks **Peek** through AccessKit and verifies the exact six-line function body. A missing or incorrect preview fails the test. The test uses same-file calls with unique names. A [separate 24,000-line probe](../deep-read/VALIDATION.md#desktop-frame-test) covers cross-file definitions.

## Reproduce on Linux

Use a trusted checkout. Run the driver once per size so the peak resident memory reflects only one Rust test process, including indexing. The source tree is temporary. No generated Python project code runs. The command below obtains the test executable from Cargo without assuming a particular output directory.

```sh
set -e
artifacts=$(mktemp)
cargo test --release --locked -p repowalk-gui --no-run --message-format=json > "$artifacts"
bin=$(python3 -c 'import json,sys
print(next(r["executable"] for r in map(json.loads, sys.stdin)
           if r.get("executable") and r["profile"]["test"]))' < "$artifacts")
rm "$artifacts"
for lines in 10000 100000 1000000 5000000
do
  python3 -B benchmarks/field/desktop.py --test-bin "$bin" --lines "$lines"
done
```

## Linux release results

Rust 1.101.0 on an Intel Xeon Platinum 8573C, four-CPU quota and 16 GiB of memory. These timings include headless app frames on a shared machine. Each row has one index build, five opens, 100 warm selection jumps and 100 definition previews. The p95 is observation 95 of 100 after sorting. Indexing is a cold index build through `pipeline::build_index`. The full CLI `learn` operation also constructs analysis data.

### Initial build at 603ceec

| Source lines | Symbols | Index s | Open median ms | Open max ms | Jump p95 ms | Peek p95 ms | Peak RSS MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 1,000 | 0.121 | 6.25 | 17.09 | 3.82 | 1.81 | 26.8 |
| 100,000 | 10,000 | 0.870 | 6.57 | 17.76 | 10.78 | 11.35 | 37.5 |
| 1,000,000 | 100,000 | 11.037 | 31.24 | 78.20 | 74.95 | 57.51 | 180.6 |
| 5,000,000 | 500,000 | 56.192 | 458.75 | 759.12 | 913.10 | 859.54 | 852.8 |

### File list changes at 0faae70

| Source lines | Symbols | Index s | Open median ms | Open max ms | Jump p95 ms | Peek p95 ms | Peak RSS MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 1,000 | 0.071 | 7.78 | 37.41 | 4.58 | 4.72 | 27.4 |
| 100,000 | 10,000 | 0.482 | 6.83 | 17.23 | 2.79 | 1.76 | 35.8 |
| 1,000,000 | 100,000 | 4.558 | 7.83 | 19.36 | 2.56 | 3.29 | 179.6 |
| 5,000,000 | 500,000 | 27.512 | 30.18 | 206.18 | 4.17 | 25.25 | 852.8 |

Every run checked all five opens, 100 jumps and 100 previews. The initial build exceeded the 50 ms jump target at one and five million lines. The second build includes the [visible file list change](https://github.com/hassanraza-ai/repowalk/commit/fb291b488a44e896eb6cc2c45f182188b95767e1). Its warm jump and Peek p95 values met the proposed 50 ms and 100 ms targets at all four sizes. The initial run shared CPU time with compilation and full-project measurements. The second ran under lighter load. The difference between rows cannot isolate the effect of the code change.

### Repeat the slowest opening case

One five-million-line open in the second build took 206.18 ms. Two further runs of the same optimized executable with fresh fixtures recorded the following values. All 200 additional jumps and 200 additional preview checks passed.

| Run | Index s | Open median ms | Open max ms | Jump p95 ms | Peek p95 ms | Peak RSS MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 30.808 | 21.47 | 47.57 | 2.33 | 21.15 | 852.8 |
| 3 | 32.842 | 40.15 | 57.56 | 6.82 | 38.32 | 852.0 |

The 100 ms open budget was exceeded in one of three runs. The probe reports a maximum, so it cannot determine how many individual opens in that run exceeded the target. Repeat on controlled hardware before using this as a release gate. [Separate debug results](RECHECK.md#desktop-navigation-at-four-sizes) cover a different profile.

### Cross-file check

Run `cargo test --release --locked -p repowalk-gui deep_read_frame_profile -- --ignored --nocapture`. Both builds also passed this check on a single 24,000-line source with a second definition file.

| Revision | First frame ms | Indexed target ready ms | Jump p95 ms | Cross-file Peek p95 ms |
| --- | ---: | ---: | ---: | ---: |
| 603ceec | 40.95 | 201.48 | 6.48 | 2.27 |
| 0faae70 | 11.48 | 231.56 | 3.99 | 3.13 |

The first frame can show plain text while syntax details load in the background. Target readiness exceeded 100 ms on both runs. The much lower warm preview numbers apply only after a target is available. None of these probes measures native window startup, graphics frame rate or human task performance.
