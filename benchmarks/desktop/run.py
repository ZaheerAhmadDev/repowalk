"""Build a temporary instrumented desktop binary on GitHub-hosted machines."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def instrument(source, probe):
    constructor = "Box::new(app::App::new(cc))"
    if source.count(constructor) != 1:
        raise ValueError("Desktop startup changed. Review the test wrapper.")
    replacement = "Box::new(DesktopProbe { inner: app::App::new(cc), step: 0 })"
    return source.replace(constructor, replacement) + "\n" + probe


def main():
    if os.environ.get("GITHUB_ACTIONS") != "true" or os.environ.get("PROBE_HOST") != "github-hosted":
        raise RuntimeError("Disposable hosted runners only")
    main_rs = Path("crates/gui/src/main.rs")
    original = main_rs.read_bytes()
    probe = Path(__file__).with_name("probe.rs").read_text(encoding="utf-8")
    wrapped = instrument(original.decode("utf-8"), probe)
    try:
        main_rs.write_bytes(wrapped.encode("utf-8"))
        subprocess.run(["cargo", "build", "--locked", "-p", "repowalk-gui"], check=True)
    finally:
        main_rs.write_bytes(original)
    binary = Path("target/debug/repowalk-gui")
    if sys.platform == "win32":
        binary = binary.with_suffix(".exe")
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp) / "demo"
        root.mkdir()
        (root / "example.py").write_text("def paletteprobe():\n    return 42\n", encoding="utf-8")
        result = subprocess.run([binary.resolve(), root], timeout=90, stdout=subprocess.PIPE,
                                text=True, encoding="utf-8", errors="replace")
        print(result.stdout)
        result.check_returncode()
        for message in ("indexed example.py", "palette text accepted at step 5",
                        "palette text accepted at step 13", "narrow window", "complete"):
            if "PROBE " + message not in result.stdout:
                raise RuntimeError(f"Missing desktop confirmation: {message}")


if __name__ == "__main__":
    main()
