# Memory during analysis cache writes

The pinned Django run produced an `analysis.json` of roughly 3 GiB. The old save path cloned the full analysis and serialized it into a second byte buffer. [The writer change](https://github.com/hassanraza-ai/repowalk/commit/f9f86f9) borrows a current-version analysis and writes through a buffered temporary file. A mismatched version still needs a normalized copy. The writer flushes explicitly and drops its handle before invalidating the old stamps and renaming the file.

## Reproduce the isolated comparison

Use a disposable checkout of each revision on the same Linux machine. Add the following as `crates/core/examples/save_probe.rs` and build with `CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -p repowalk-core --example save_probe`. Run each example in a fresh process against a new empty directory. Measure only that process, including construction of the input, with Linux maximum resident set size.

```rust
use repowalk_core::analysis::{self, Analysis, UseKind, UseSite};
use std::path::Path;

fn main() {
    let mut a = Analysis::new();
    let site = UseSite {
        target: "app.py:1".into(),
        file: "app.py".into(),
        line: 7,
        col: 3,
        kind: UseKind::Call,
        snippet: "x".repeat(1024),
    };
    a.uses = vec![site; 100_000];
    analysis::save(Path::new(&std::env::args().nth(1).unwrap()), &a).unwrap();
}
```

```sh
root=$(mktemp -d)
/usr/bin/time -v target/debug/examples/save_probe "$root"
wc -c "$root/.repowalk/analysis.json"
sha256sum "$root/.repowalk/analysis.json"
```

| Writer | Peak RSS (KiB) | JSON bytes |
| --- | ---: | ---: |
| Before | 343,620 | 110,600,105 |
| Buffered | 118,448 | 110,600,105 |

Both files had SHA-256 `7c3c83c138df167233e7471d7af3f9152112664e0c90b4217f3a9f4977d5dcf3`. These single runs used Rust 1.101 on Linux x86-64 with the probe linked against debug workspace libraries. The parent recorded each child's peak with `getrusage`. This isolates a synthetic save. It cannot predict the peak memory of an entire Django analysis, cache reload or packaged desktop session.

Run `cargo test --locked -p repowalk-core --lib analysis::tests` to check compatibility. The regression compares escaped UTF-8 bytes, exercises a non-current input version and checks that a failed attempt to open the temporary file leaves both the old cache and stamps intact.

## Avoiding warm rewrites

[Warm analysis reuse](https://github.com/hassanraza-ai/repowalk/commit/2be1683) keeps the existing analysis file when the analysis and producer stamps loaded successfully, the source fingerprints match, no entries were dropped, no files need analysis and the derived module graph is identical. The small stamp file records the latest reanalysis count, even on a transition to zero. The learn operation still reads the cache, checks source fingerprints and rebuilds the module graph.

The regression makes `analysis.json.tmp` unavailable after a successful learn. A second unchanged learn then succeeds, emits the final progress event and reports zero reanalyzed files. A separate check damages the module list and another inserts an orphaned variable. Both require replacement of the on-disk analysis, even with unchanged sources. Run `cargo test --locked -p repowalk-core --lib learn::tests` and `cargo test --locked -p repowalk-core --test v2_acceptance`.

## Repeated references on a minified line

A script reference used to copy its entire trimmed line. A single generated file named `min.js` containing `go();` repeated 4,000 times on one line followed by a newline produced 8,000 recorded sites. Each call and identifier retained a separate copy of that 20,000-byte line.

[Bounded script previews](https://github.com/hassanraza-ai/repowalk/commit/fa50224) keep trimmed lines of up to 2,048 bytes intact. Longer lines display a window around the 1-based byte column, widened to whole UTF-8 characters. An ellipsis marks each omitted side. Locations retain the original column and line. Code that needs the exact full row, including local trace verification, may decline a clipped preview. The lineage reader continues to exclude rows over its 2,048-byte limit. The new learn revision invalidates old analysis stamps.

Run `cargo test --locked -p repowalk-core --lib analyze::ts::tests` to check the long-line fixture, multibyte characters, CRLF and ordinary trimmed text. Reproduce the synthetic measurement in a fresh temporary directory with the release CLI on Linux.

```sh
root=$(mktemp -d)
python3 -c 'print("go();" * 4000)' > "$root/min.js"
/usr/bin/time -v repowalk learn "$root"
wc -c "$root/.repowalk/analysis.json"
```

| Release CLI | Sites | Snippet bytes | JSON bytes | Peak RSS (KiB) |
| --- | ---: | ---: | ---: | ---: |
| Before | 8,000 | 160,000,000 | 160,647,831 | 168,424 |
| Revision 8 | 8,000 | 16,429,546 | 17,077,377 | 28,616 |
| Revision 9 | 8,000 | 2,111,592 | 2,759,423 | 14,920 |

The probe compared one release process per version on the same Linux host. The baseline used 34f7d29. The second binary included the warm-cache and preview changes. All 8,000 previews still contained the call. No participant tasks or full-project speedups can be inferred from this synthetic example.

## Matching declarations and uses in scripts

The JS/TS analyzer keeps a set of declaration locations and groups references and declarations by name before comparing scopes. Per-name vectors keep declaration order, so a tied scope still uses the first declaration. A file with many declarations of the same name can still require many scope comparisons.

The synthetic fixture was a fresh directory named `study` containing `vars.ts`. For each size below, generate one assignment per line with `for i in range(1, size + 1): print(f"const item{i} = item{i-1};")` in Python. Run a release CLI `learn` once per fresh tree. Keep the directory basename constant across revisions because it becomes a module ID in the analysis. Verify `sha256sum study/.repowalk/analysis.json` on each pair.

| Declarations | Earlier user CPU seconds | Indexed user CPU seconds | Analysis SHA-256 comparison |
| ---: | ---: | ---: | --- |
| 2,500 | 0.115 | 0.057 | Identical |
| 5,000 | 0.513 | 0.120 | Identical |
| 10,000 | 3.256 | 0.285 | Identical |
| 20,000 | 11.961 | 0.550 | Identical |

The earlier binary already had bounded previews. Each count corresponds to one cold invocation per version on the shared Linux machine, with user CPU time from the change in child-process `ru_utime`. These are individual samples and do not measure interactive latency. The 20,000-declaration files shared SHA-256 `4d2f15c8f4ec106fa07cb9a84666c78647764ab50693640dac7277f8a7d3eaa5`. The focused regression `script_lookup_keeps_scope_order_counts_and_unbound_names` also checks shadowing and a name with no local declaration.

## Revision 9 and warm reloads

[Revision 9](https://github.com/hassanraza-ai/repowalk/commit/856db31) retains complete trimmed JS and TS lines up to 2,048 bytes. For longer lines it stores a 256-byte window around the original column, rounded out to UTF-8 boundaries. A space outside each ellipsis marks an omitted side. The original location remains available. `UseSite::complete_snippet` rejects these partial rows so lineage and trace checks cannot mistake a fragment for the complete source. The learn revision invalidates older stamps.

Analysis files larger than 256 MiB deserialize from a buffered reader. Smaller files retain the slice parser. This avoids holding an additional large input buffer during reload. The [Next.js retest](FIELD-RESULTS.md#revision-9-under-4-gib) completed under the same 4 GiB address-space limit that previously failed. Peak RSS was 2,572.9 MiB cold and 1,944.3 MiB warm.
