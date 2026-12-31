---
name: readme-evidence
description: Use when refreshing RepoWalk’s README charts, Kanban counts or visual examples after a merge.
---

# Refresh the visual README

Use the same Git commit for the board caption, link, counts and phase breakdown. Work from the repository root. Replace the revision below when the snapshot changes.

```sh
python3 - 9a198d3 <<'PY'
import collections, json, subprocess, sys
def git(*args):
    return subprocess.check_output(["git", *args], text=True)
revision = git("rev-parse", sys.argv[1]).strip()
files = git("ls-tree", "-r", "--name-only", revision, "board/tasks/").splitlines()
tasks = [json.loads(git("show", revision + ":" + f)) for f in files if f.endswith(".json")]
print(revision, len(tasks))
for key in ("status", "phase"):
    print(collections.Counter(task[key] for task in tasks))
PY
```

- Write zeroes for missing statuses. Match the six phase widths to their share of the total, excluding the gaps. Check the SVG description and Markdown alt text too.
- Keep roadmap acceptance separate. A closed board can still have developer trials pending.
- For desktop timings, take all four rows from one build in `docs/understand-verify/DESKTOP-SCALE.md`. Use the median for opens and p95 for jumps and previews. Label the shared scale and preserve the outlier in prose.
- Recheck each source line link against its tagged or local file. Re-run examples before claiming observed behavior. Preserve `#downloads`, `#try-deep-read` and `#try-the-cli` for incoming links.
- Render with images enabled in both themes at phone and desktop widths. Check high-contrast text, readable labels, a static view with reduced motion, and keyboard-accessible links to full results.
