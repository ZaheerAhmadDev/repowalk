#!/bin/sh
# From the root of a checkout with 8872bc8 in history.
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git show 8872bc8:crates/core/src/refs.rs > "$work/baseline.rs"
cp crates/core/src/refs.rs "$work/candidate.rs"
cp benchmarks/refs/lookup.rs "$work/main.rs"
rlib=$(cargo build --locked -p repowalk-core --message-format=json | python3 -c '
import json, sys
for row in map(json.loads, sys.stdin):
    if row.get("target", {}).get("name") == "repowalk_core":
        for path in row.get("filenames", []):
            if path.endswith(".rlib"):
                print(path)')
test -f "$rlib"
rustc -O --edition 2021 -L "dependency=$(dirname "$rlib")/deps" --extern "repowalk_core=$rlib" "$work/main.rs" -o "$work/probe"
"$work/probe"
