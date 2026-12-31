"""Run one indexed Code profile on a fresh Python scale fixture on Linux."""
import argparse
import os
from pathlib import Path
import resource
import subprocess
import tempfile

from scale import SIZES, module


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--test-bin", type=Path, required=True)
    parser.add_argument("--lines", type=int, required=True, choices=SIZES)
    args = parser.parse_args()
    files = args.lines // 1000
    with tempfile.TemporaryDirectory(prefix="repowalk-code-") as folder:
        for index in range(files):
            path = Path(folder) / f"metrics_{index:04}.py"
            path.write_text(module(index), encoding="utf-8")
        test = "app::shell_probe::desktop_scale_probe::indexed_code_at_scale"
        result = subprocess.run(
            [args.test_bin.resolve(), "--exact", test, "--ignored", "--nocapture"],
            env=dict(os.environ, RW_SCALE_ROOT=folder, RW_SCALE_FILES=str(files)),
            check=True, stdout=subprocess.PIPE, text=True,
        )
        print(result.stdout)
        if "1 passed;" not in result.stdout:
            raise SystemExit("The expected GUI probe did not run")
        print("Peak RSS (KiB)", resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)


if __name__ == "__main__":
    main()
