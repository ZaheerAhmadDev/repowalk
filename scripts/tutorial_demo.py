"""Build a fresh checkout lab. Run only test_checkout.py, never the API stubs."""
from pathlib import Path
import sys

import review_demo


def create(destination):
    patch = review_demo.PATCH.copy()
    del patch["orders/stock.py"]  # Use the working stock implementation.
    patch["test_checkout.py"] = patch["test_checkout.py"].replace(
        "assert result is not None", 'assert result["postage"] == 350'
    )
    review_demo.create(destination, patch=patch)
    with (destination / ".git/info/exclude").open("a", encoding="utf-8") as ignore:
        ignore.write("\n__pycache__/\n.pytest_cache/\n.coverage\n.repowalk/\n")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Supply a new directory for the checkout lab.")
    create(Path(sys.argv[1]))
