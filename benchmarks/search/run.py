"""Time both rankers against a shared synthetic index from the checkout root."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

with tempfile.TemporaryDirectory(prefix="rw-search-") as folder:
    work = Path(folder)
    (work / "baseline.rs").write_bytes(subprocess.check_output(
        ["git", "show", "9dc4298:crates/core/src/search.rs"]))
    shutil.copy("crates/core/src/search.rs", work / "candidate.rs")
    shutil.copy("benchmarks/search/lookup.rs", work / "main.rs")
    artifacts = subprocess.check_output(
        ["cargo", "build", "--locked", "-p", "repowalk-core", "--message-format=json"])
    libraries = {}
    # Cargo can put each crate in its own output directory. rustc needs
    # transitive libraries and derive macros as well as the direct externs.
    dependencies = set()
    for row in map(json.loads, artifacts.splitlines()):
        name = row.get("target", {}).get("name")
        for path in row.get("filenames", []):
            if path.endswith((".rlib", ".so", ".dylib", ".dll")):
                dependencies.add(Path(path).parent)
            if name in ("repowalk_core", "serde") and path.endswith(".rlib"):
                libraries[name] = Path(path)
    exe = work / "lookup"
    subprocess.run([
        "rustc", "-O", "--edition=2021",
        *(f"-Ldependency={path}" for path in sorted(dependencies)),
        "--extern", f"repowalk_core={libraries['repowalk_core']}",
        "--extern", f"serde={libraries['serde']}", work / "main.rs", "-o", exe
    ], check=True)
    subprocess.run([exe], check=True)
