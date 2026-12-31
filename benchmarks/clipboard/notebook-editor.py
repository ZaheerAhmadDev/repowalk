"""Drive a real Notebook export and a disposable extension host on private X11."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
import time


def write_clipboard(value):
    subprocess.run(["xclip", "-selection", "clipboard", "-in"], input=value,
                   text=True, timeout=5, check=True, stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL)


def main():
    if os.environ.get("PRIVATE_DISPLAY") != "github-hosted" or not os.getenv("DBUS_SESSION_BUS_ADDRESS"):
        raise SystemExit("Requires the private workflow display")
    helpers = runpy.run_path(str(Path(__file__).with_name("dirty-close.py")))
    helpers["Atspi"].init()
    click, send, locate = (helpers[k] for k in ("click", "send", "locate"))
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory)
        root = base / "demo"
        root.mkdir()
        (root / "sample.ts").write_text("function twice(x: number) {\n  return x * 2\n}\nconst output = twice(21)\n", encoding="utf-8")
        profile = base / "profile"
        (profile / "User").mkdir(parents=True)
        (profile / "User/settings.json").write_text(json.dumps({
            "telemetry.telemetryLevel": "off", "update.mode": "none",
            "extensions.autoCheckUpdates": False, "extensions.autoUpdate": False,
        }))
        app = subprocess.Popen(["target/debug/repowalk-gui", root, "--code", "sample.ts:4"])
        try:
            time.sleep(5)
            click("Notebook")
            click("Share reading locations")
            locate("Prepare locations")
            click("", source=True)
            write_clipboard("RepoWalk trail v1\nb2b1759e6bdbf06c\t60\t65\tsample.ts\n")
            send("keydown", "ctrl")
            send("key", "v")
            send("keyup", "ctrl")
            locate("sample.ts", source=True)
            click("Validate and append")
            locate("Added 1 stops to revisit.")
            write_clipboard("sentinel")
            click("Prepare locations")
            click("Copy locations")
            locate("Copied locations.")
            command = ["code", "--wait", "--verbose", "--disable-workspace-trust", "--skip-welcome", "--skip-release-notes",
                       "--disable-gpu", f"--user-data-dir={profile}", f"--extensions-dir={base / 'extensions'}",
                       f"--extensionDevelopmentPath={Path('editors/vscode').resolve()}",
                       f"--extensionTestsPath={Path(__file__).with_name('editor-host.cjs').resolve()}", root]
            try:
                result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                        timeout=120, text=True, errors="replace")
            except subprocess.TimeoutExpired as exc:
                print((exc.stdout or b"")[-1800:].decode(errors="replace"))
                raise
            print(result.stdout[-2000:])
            result.check_returncode()
            if "Verified Notebook to VS Code selection on line 4" not in result.stdout:
                raise RuntimeError("Missing live editor confirmation")
        finally:
            if app.poll() is None:
                app.terminate()
            app.wait(timeout=10)


if __name__ == "__main__":
    main()
