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
