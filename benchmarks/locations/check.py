"""Exercise body-line lookup on one real source blob per pinned project."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

# Each chosen statement is inside the pinned definition, past its signature.
BODY = {
    "hassanraza-ai/repowalk": (93, "self.spatial.follow"),
    "pallets/flask": (385, "session.pop"),
    "expressjs/express": (40, "next();"),
    "fastapi/fastapi": (16, "return commons"),
    "BurntSushi/ripgrep": (44, "match run("),
    "django/django": (140, "self._middleware_chain("),
    "react/react": (84, "return dispatcher.useState("),
    "vercel/next.js": (9, "res.status(200)"),
    "excalidraw/excalidraw": (4600, "if (this.state.contextMenu)"),
    "prometheus/prometheus": (588, "h.Listener()"),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("clones", type=Path)
    parser.add_argument("--cli", type=Path, required=True)
    args = parser.parse_args()
    cli = args.cli.resolve(strict=True)
    targets = Path(__file__).resolve().parents[1] / "field" / "targets.json"
    pins = json.loads(targets.read_text(encoding="utf-8"))
    if set(BODY) != {p["repo"] for p in pins}:
        raise ValueError("Refresh the body locations for the new field targets")
    misses = 0
    for pin in pins:
        repo, path = pin["repo"], pin["path"]
        line, text = BODY[repo]
        clone = args.clones / repo.split("/")[-1]
        blob = subprocess.check_output([
            "git", "--no-replace-objects", "-C", clone, "cat-file", "blob",
            pin["sha"] + ":" + path,
        ], timeout=30)
        if text not in blob.decode("utf-8").splitlines()[line - 1]:
            raise ValueError(f"{repo} statement changed")
        with tempfile.TemporaryDirectory(prefix="rw line ") as folder:
            source = Path(folder) / path
            if not source.resolve().is_relative_to(Path(folder).resolve()):
                raise ValueError("Invalid target path")
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(blob)
            card = subprocess.check_output(
                [cli, "explain", f"{path}:{line}"], cwd=folder, text=True, timeout=90
            ).splitlines()
        ok = (len(card) >= 2 and card[0].strip() == pin["symbol"]
              and card[1].strip() == f"{path}:{pin['line']}")
        print(repo, line, "pass" if ok else "miss", flush=True)
        misses += int(not ok)
    if misses:
        raise SystemExit(f"{misses} location checks failed")


if __name__ == "__main__":
    main()
