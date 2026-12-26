"""Create two illustrative Git histories. No application code is executed."""
import os
import subprocess
import sys
from pathlib import Path


def create(root):
    root.mkdir(parents=True, exist_ok=False)
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}

    def git(*args):
        subprocess.run(["git", "-c", "user.name=Example", "-c", "user.email=demo@example.invalid",
                        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + os.devnull,
                        *args], cwd=repo, env=env, check=True)

    for name, revisions in {
        "storefront": [
            ("Start checkout", {"client.ts": """export function submitOrder() {
  return fetch("/checkout", {method: "POST"});
}
"""}),
            ("Show delivery options", {"shipping.ts": """export function loadOptions() {
  return fetch("/shipping");
}
"""}),
            ("Load shipping before checkout", {"cart.ts": """import { loadOptions } from './shipping';
import { submitOrder } from './client';

export function preview() {
  return loadOptions();
}
export function confirm() {
  return submitOrder();
}
"""}),
        ],
        "orders": [
            ("Add checkout route", {"orders.py": """@app.post("/checkout")
def place_order():
    return save_order()
"""}),
            ("Read shipping options", {"delivery.py": """@app.get("/shipping")
def options():
    return load_rates()
"""}),
        ],
    }.items():
        repo = root / name
        repo.mkdir()
        git("init", "-q")
        for message, files in revisions:
            for path, text in files.items():
                (repo / path).write_text(text, encoding="utf-8")
            git("add", "-f", "--", *files)
            git("commit", "-qm", message)
        print(repo.resolve())


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Supply a new directory for the two example checkouts.")
    create(Path(sys.argv[1]))
