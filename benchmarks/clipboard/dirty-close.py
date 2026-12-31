"""Send OS close requests to a disposable source editing session under Xvfb."""
import os
from pathlib import Path
import subprocess
import tempfile
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def send(*args):
    subprocess.run(["xdotool", *args], check=True, timeout=10)
    time.sleep(0.6)


def locate(label, source=False):
    for _ in range(18):
        while GLib.MainContext.default().iteration(False):
            pass
        names = []
        try:
            stack = [Atspi.get_desktop(0)]
            while stack:
                node = stack.pop()
                if not node:
                    continue
                name = node.get_name()
                if name:
                    names.append(name[:40])
                if source:
                    text = node.get_text_iface()
                    value = Atspi.Text.get_text(text, 0, -1) if text is not None else ""
                    match = label in value
                    if node.get_state_set().contains(Atspi.StateType.EDITABLE):
                        names.insert(0, f"editable: {value[:80]!r}")
                    match = match and node.get_state_set().contains(Atspi.StateType.EDITABLE)
                else:
                    match = name == label
                if match:
                    rect = Atspi.Component.get_extents(node, Atspi.CoordType.SCREEN)
                    if rect.width > 0 and rect.height > 0:
                        print("Located", label, rect.x, rect.y, rect.width, rect.height)
                        if source:
                            return str(rect.x + 24), str(rect.y + 9)
                        return str(rect.x + rect.width // 2), str(rect.y + rect.height // 2)
                for i in range(node.get_child_count()):
                    stack.append(node.get_child_at_index(i))
        except GLib.Error:
            pass
        time.sleep(0.4)
    print("Available controls", names[:45])
    raise RuntimeError(f"Missing control {label}")


def click(label, source=False):
    x, y = locate(label, source)
    send("mousemove", x, y, "click", "1")


def close():
    send("keydown", "alt")
    send("key", "F4")
    send("keyup", "alt")


def verify(root):
    path = root / "sample.py"
    original = b"def dirty_sample():\n    return 42\n"
    path.write_bytes(original)
    app = subprocess.Popen(["target/debug/repowalk-gui", root, "--code", "sample.py:1"])
    try:
        time.sleep(4)
        click("Edit")
        time.sleep(1)
        click("dirty_sample", source=True)
        send("key", "Home")
        send("type", "--delay", "140", "unsavedprobe")
        locate("unsavedprobe", source=True)
        close()
        click("Keep editing")
        locate("unsavedprobe", source=True)
        print("Verified that cancelling native close preserved the edit")
        close()
        click("Discard edits and quit")
        if app.wait(timeout=15) != 0 or path.read_bytes() != original:
            raise RuntimeError("Unexpected exit status or on-disk edit")
        print("Verified discard closed the application without changing disk contents")
    finally:
        if app.poll() is None:
            app.kill()
            app.wait()


if __name__ == "__main__":
    if os.environ.get("PRIVATE_DISPLAY") != "github-hosted" or not os.getenv("DBUS_SESSION_BUS_ADDRESS"):
        raise SystemExit("Requires the isolated hosted display")
    Atspi.init()
    with tempfile.TemporaryDirectory() as folder:
        verify(Path(folder))
