# Check which declaration contains a line

Use local clones with the exact Git objects in [targets.json](../field/targets.json).
From the RepoWalk checkout run the following commands.

```sh
cargo build --locked -p repowalk-cli
python3 -I -B benchmarks/locations/check.py /path/to/clones --cli target/debug/repowalk
```

The script extracts one pinned blob at a time, confirms a statement inside the
function and runs the built CLI from a fresh directory. It compares the name and
definition location in the card with the hand-checked target. It never executes
project code. All ten checks passed on Linux with the CLI changes in 0faae6a.

| Project | Body line | Expected definition | Start |
| --- | ---: | --- | ---: |
| RepoWalk | 93 | go | 89 |
| Flask | 385 | get_flashed_messages | 352 |
| Express | 40 | andRestrictToSelf | 36 |
| FastAPI | 16 | read_items | 15 |
| ripgrep | 44 | main | 43 |
| Django | 140 | get_response | 136 |
| React | 84 | useState | 80 |
| Next.js | 9 | handler | 5 |
| Excalidraw | 4600 | handleCanvasPointerDown | 4593 |
| Prometheus | 588 | Run | 585 |

This isolates enclosing declarations. The [full project benchmark](../field/README.md)
separately tests unqualified search across competing files. Neither evaluates
runtime behavior or how long it takes a new user to find an answer.
