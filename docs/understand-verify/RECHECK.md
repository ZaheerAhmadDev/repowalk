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
