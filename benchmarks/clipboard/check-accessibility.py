"""Verify the focused field through the private test session's accessibility bus."""
import os
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def check(expected):
    stack = [Atspi.get_desktop(0)]
    focused = []
    visited = 0
    while stack and visited < 4096:
        node = stack.pop()
        if node is None:
            continue
        visited += 1
        if node.get_state_set().contains(Atspi.StateType.FOCUSED):
            role = node.get_role_name()
            focused.append(role)
            text = node.get_text_iface()
            if text is not None and Atspi.Text.get_text(text, 0, -1) == expected:
                print(f"AT-SPI confirmed focused {role}, {len(expected)} characters")
                return True
        for i in range(node.get_child_count()):
            stack.append(node.get_child_at_index(i))
    print(f"AT-SPI inspected {visited} nodes, focused roles {focused}")
    return False


if __name__ == "__main__":
    if os.environ.get("PRIVATE_DISPLAY") != "github-hosted" or not os.getenv("DBUS_SESSION_BUS_ADDRESS"):
        raise SystemExit("Requires the isolated hosted session")
    Atspi.init()
    for attempt in range(6):
        try:
            if check(sys.argv[1]):
                break
        except GLib.Error as exc:
            print("AT-SPI service not ready", exc.code)
        time.sleep(0.5)
    else:
        raise SystemExit("Expected accessible text was not focused")
