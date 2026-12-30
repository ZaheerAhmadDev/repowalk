# Deep Read validation

## Repeatable checks

Run from the repository root.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --locked -p repowalk-gui deep_read
cargo run --locked -p repowalk-core --example bench_reader
cargo test --release --locked -p repowalk-gui deep_read_frame_profile -- --ignored --nocapture
```

The Deep Read desktop probes use the real eframe application. One test navigates ten stops, goes back through all ten and then forward while retaining unsaved text. The other builds an index from RepoWalk’s own Atlas and spatial map sources, follows a selected argument to its parameter, returns, opens the scenario panel and saves the original selection.

| Concern | Evidence |
| --- | --- |
| Source alignment | UTF-8 before a token, CRLF and two calls on one line in core reader tests |
| Receiver and argument identity | Atlas vs Map, direct parameter positions and arity rejection |
| Local scoping | Rust shadowing and a callback that masks a possible target |
| Data transformations | A renamed checkout amount in JavaScript, TypeScript, Rust and Python |
| Guard semantics | Early returns, else, stale inner guard and a write outside it |
| Changes | An identical field assignment that moved outside a condition |
| Runtime evidence | Trace order, repeated calls, ambiguous and unresolved positions, separate LCOV hits |
| Persistence | Stale note fallback, Markdown escaping and revision-aware links |
| Privacy | The metadata-only draft excludes a private identifier. No external model requests are needed. |

## Measurement

The diagnostic fixture generates 4,000 Rust functions occupying 24,000 lines. It collects 300 distributed selections and parameter lookups in one process. On an AMD EPYC 9V74 cloud machine with a four-core CPU quota, a development build took roughly 336 ms to build the source tree. Warm selection p95 was 1.29 ms and warm parameter lookup p95 was 18.4 microseconds in the initial run. These measurements exclude disk reads, GUI presentation and cold cross-file navigation. A file larger than 128 KiB can present plain lines while its syntax tree is being built.

### Desktop frame test

The optional test opens a generated 24,000-line Rust source in the actual Code workspace using a 1280 × 800 headless eframe harness. The index includes 4,000 functions in that file and a definition in another file. Index preparation happens before timing. File open starts without an editor buffer and ends at the first app frame. The OS may cache file contents. Background parsing can finish after that frame. A separate timer stops when the definition becomes available.

Every jump selects a distributed call line, checks the position and confirms that the previous preview closed. Every Peek uses the accessibility action and checks the new preview body against the other file. The times include the app's frame processing and accessibility tree. They exclude GPU presentation, physical input devices and application startup. The peak memory figure covers the test process including fixture construction.

## Manual acceptance study

Run the same unfamiliar, locally available change in the baseline and current versions. Alternate the starting version across five developers. Give them no source locations in advance. Ask each person to locate the write, explain a skipped call, follow a renamed amount, identify a branch with missing execution evidence and return to their starting expression. Record time, wrong jumps, lost positions and success per task. Keep actual usability findings separate from automated tests. This study needs human participants and has not been performed.

## Full source reference check

Reproduce the integration check in a scratch directory. The CLI writes local analysis data alongside the copied sources. Adjust the two definition line numbers if the methods move.

```sh
sample=$(mktemp -d)
git archive 48fef6b crates | tar -x -C "$sample"
cargo build --locked -p repowalk-cli
target/debug/repowalk refs crates/gui/src/atlas/mod.rs:111 "$sample"
target/debug/repowalk refs crates/gui/src/atlas/spatial.rs:34 "$sample"
python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["reanalyzed"])' "$sample/.repowalk/analysis-stamps.json"
```

The three-argument call at `atlas/mod.rs:93` resolved to `Map::follow`. Only the single-argument call in `app.rs` resolved to `Atlas::follow`. Nine name-only candidates remained separate. With 164 files including 158 Rust sources, the unchanged sample required zero files to be reanalyzed on both repeat queries. Each CLI invocation still loads the repository and computes repository-level results.
