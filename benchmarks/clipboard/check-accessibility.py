"""Verify the focused field through the private test session's accessibility bus."""
import os
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


DESTINATIONS = {"Overview", "Explore", "Code", "Review", "Health", "Notebook"}


def check(expected, destination=False):
    stack = [Atspi.get_desktop(0)]
    focused = []
    controls = []
    selected = []
    visited = 0
    while stack and visited < 4096:
        node = stack.pop()
        if node is None:
            continue
        visited += 1
        states = node.get_state_set()
        if destination:
            name = node.get_name()
            if name in DESTINATIONS:
                active = any(states.contains(flag) for flag in (
                    Atspi.StateType.SELECTED, Atspi.StateType.CHECKED, Atspi.StateType.PRESSED
                ))
                controls.append((name, node.get_role_name(), active))
                if active:
                    selected.append(name)
        elif states.contains(Atspi.StateType.FOCUSED):
            role = node.get_role_name()
            focused.append(role)
            text = node.get_text_iface()
            if text is not None and Atspi.Text.get_text(text, 0, -1) == expected:
                print(f"AT-SPI confirmed focused {role}, {len(expected)} characters, name={node.get_name()!r}")
                return node.get_name() == "Command palette"
        for i in range(node.get_child_count()):
            stack.append(node.get_child_at_index(i))
    if destination:
        print("AT-SPI navigation", controls)
        return selected == [expected] and {row[0] for row in controls} == DESTINATIONS
    print(f"AT-SPI inspected {visited} nodes, focused roles {focused}")
    return False


if __name__ == "__main__":
    if os.environ.get("PRIVATE_DISPLAY") != "github-hosted" or not os.getenv("DBUS_SESSION_BUS_ADDRESS"):
        raise SystemExit("Requires the isolated hosted session")
    Atspi.init()
    for attempt in range(6):
        try:
            if check(sys.argv[1], sys.argv[2:] == ["--destination"]):
                break
        except GLib.Error as exc:
            print("AT-SPI service not ready", exc.code)
        time.sleep(0.5)
    else:
        raise SystemExit("Expected accessible text or destination state was missing")
