# Measuring RepoWalk on large projects

Run from the checkout root on Linux or macOS with Python 3. Each command measures the CLI. The existing `scripts/bench.sh` still measures repeated maps of this checkout.

~~~sh
cargo build --release --locked -p repowalk-cli
python3 scripts/bench_scale.py --timeout 60
# Smaller run or a preserved build
python3 scripts/bench_scale.py 1000 --binary target/release/repowalk
~~~

The script builds temporary Python packages with chains of 100 functions, one per file. Each file imports an external module. All except the first in each package import and call the previous file. Source generation and cleanup are outside the timer. The script does not run the generated code. Each JSON line covers a new CLI process from startup through exit, including cache I/O. A cold run has no RepoWalk cache. A warm run reuses it. OS filesystem caches are uncontrolled. The script checks file and symbol counts against CLI output and reanalysis counts against the stamp file. A timeout or mismatch fails the benchmark, skips the affected warm pass and continues to the next size.

## Initial measurements

Linux x86-64, 4 CPU quota, 16 GiB cgroup memory limit, rustc 1.96.0, locked release CLI. Single exploratory samples under concurrent build load. The baseline executable was built from the plan commit 3624b07, with identical product code to e92d772. The baseline stopped each process after 25 seconds. The changed build had a 60 second timeout. Timeouts give lower bounds only. Use repeated isolated samples before setting regression thresholds.

| Files | Baseline cold / warm (s) | Changed cold / warm (s) | Changed peak RSS cold / warm (MiB) |
| ---: | ---: | ---: | ---: |
| 1,000 | 0.945 / 0.383 | 0.239 / 0.079 | 17.4 / 13.4 |
| 10,000 | >25 / skipped | 1.652 / 0.512 | 108.5 / 84.5 |
| 100,000 | >25 / skipped | 22.573 / 11.114 | 953.7 / 742.0 |

The original 1,000-file runs peaked at 18.4 / 14.3 MiB. Timed-out runs provide no complete memory baseline. All completed cold runs analyzed every file and all completed warm runs reanalyzed zero files. Warm runs still walk files and load and serialize the analysis.

## Correctness comparison

Extract the same `crates` snapshot from e92d772 into a temporary directory. Run each build's `learn` in turn in that directory, moving the temporary cache aside between runs. Compare parsed index JSON excluding only `indexed_at` and compare analysis bytes. Both matched for the 118-file snapshot with 2,229 symbols and 1,812 control-flow graphs.

Previously each missed direct import scanned every known path and allocated suffix strings repeatedly. The module builder resolved all imports again and scanned the node table for missing paths. The new lookup borrows suffix slices from the same snapshot. It preserves exact-match precedence, distinct-path ambiguity and lexical tie breaking. The learn pipeline reuses resolved edges and only prepares symbol copies for files needing analysis. The public module builder still supports raw indexes. Neither cache schema changed.

These measurements cover indexing, not the GUI. Generated files have short bodies and simple paths. Additional work should measure deep trees, large individual files, high fan-in, many crate roots, GUI adoption and navigation.

## Desktop measurements and working budgets

Run `python3 -B scripts/bench_scale.py --gui 10000` after the release CLI build above. The additional opt-in test uses the debug egui harness, prepares a real catalog and metrics from the generated index, adopts the project and moves the Atlas focus through 100 evenly distributed tour stops. It asserts the selection after each frame. This excludes GPU presentation and OS window creation. Use a quiet machine and compare medians of three runs before treating movement as a regression.

| Measurement | Example run | Initial investigation threshold |
| --- | ---: | ---: |
| 100k CLI cold / warm | 22.57 / 11.11 s | 30 / 15 s |
| 100k CLI peak RSS | 954 MiB | 1,200 MiB |
| 10k GUI catalog and metrics preparation on worker | 840 ms | 1,500 ms |
| 10k headless shell creation | 116 ms | 200 ms |
| 10k GUI repository adoption | 0.041 ms | 5 ms |
| 10k first frame after adoption | 143 ms | 250 ms |
| 10k navigation median / p95 | 18.7 / 26.1 ms | 25 / 40 ms |

These are provisional diagnostic budgets for the environment above. They are separate from a production frame-rate goal. The slowest navigation step took 180 ms in the example run. Other runs exceeded 300 ms under load. Profile the worst steps separately, especially layout and scroll changes. Compare optimized native rendering before drawing conclusions about smoothness.
