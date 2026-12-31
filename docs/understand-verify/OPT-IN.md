# Six opt-in benchmark and self-check results

The default locked workspace run at [4de0baa](https://github.com/hassanraza-ai/repowalk/commit/4de0baafb166c357301392d61445fdea29bdc563) passed 686 tests with six ignored. All six opt-in tests passed separately under the release profile on Linux with Rust 1.101.0. These runs used different pinned revisions as shown below. Timings include shared-machine variation.

| Probe | Source | Evidence |
| --- | --- | --- |
| `indexed_code_at_scale` | 603ceec and 0faae70 | [Ten runs](DESKTOP-SCALE.md) checked 50 opens, 1,000 line jumps and 1,000 previews from 10,000 through five million lines. |
| `deep_read_frame_profile` | 603ceec and 0faae70 | [Cross-file check](DESKTOP-SCALE.md#cross-file-check) verified 100 jumps and 100 exact previews per build. |
| `atlas_frame_profile` | 0faae70 | On 536 indexed files from 487ebd1, all 100 tour selections matched. Median navigation was 2.05 ms, p95 was 7.10 ms and the maximum was 62.43 ms. |
| `bench_parallel_analyze_on_this_repo` | 6138050 | Sequential and four-worker counts agreed for 270 files. This single pair took 2.99 s and 1.79 s respectively. |
| `self_rule_over_this_repo_is_green` | 6138050 | Checked 745 files and 2,779 control-flow graphs with zero rule findings. |
| `measured_learn_budgets` | 4de0baa | On an export of 6138050, cold learn took 6.43 s for 745 files, including 270 analyzable files. Warm learn took 573 ms and reanalyzed zero files. Appending a comment to `crates/gui/src/graph/render.rs` took 1.39 s to relearn and reanalyzed 65 files. |

## Corrected large-file measurement

The old final timer in `measured_learn_budgets` sent 1,648 lines of Rust implementation code in `src/analyze/python.rs` to the Python analyzer with no declarations. It produced zero control-flow graphs and one variable. Its elapsed time is invalid for Rust. A regression assertion failed when the analyzer did not emit a graph for the extracted `analyze` function.

The corrected timer includes Rust symbol extraction and Rust analysis. It requires the extracted function ID to appear in the resulting control-flow graphs. With the same input it produced 58 graphs and 394 variables in 134.14 ms. The input file read and correctness assertion are outside this timer. This change affects benchmark code only.

## Reproduce

Use a disposable checkout for the self-rule check. The incremental test clears the input cache and edits a source file. Use an empty temporary export for its input. Both Git revisions below must exist locally. Run from the repository root with the corrected test.

```sh
set -eu
root=$(mktemp -d)
mkdir "$root/learn" "$root/atlas"
git archive 6138050 | tar -x -C "$root/learn"
git archive 487ebd1 | tar -x -C "$root/atlas"
VER3_BIG_REPO="$root/learn" cargo test --release --locked -p repowalk-core \
  --lib --test v2_acceptance -- --ignored --nocapture --test-threads=1
RW_BENCH_ROOT="$root/atlas" cargo test --release --locked -p repowalk-gui \
  atlas_frame_profile -- --ignored --nocapture
```

For the two Code profiles, follow the [desktop reproduction commands](DESKTOP-SCALE.md#reproduce-on-linux). The Atlas timer excludes learning, catalog preparation and shell setup. The test measures a headless frame after a selection, which does not establish a native frame rate.
