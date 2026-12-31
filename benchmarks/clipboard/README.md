# Native input and Notebook transfer

[Clipboard matrix at dc485da](https://github.com/hassanraza-ai/repowalk/actions/runs/52916701408) passed on macOS 26 arm64, Ubuntu and Windows. [Workspace CI at 758fd47](https://github.com/hassanraza-ai/repowalk/actions/runs/52913319120) passed 671 tests with five ignored, including the desktop export fixture.

The tests use two ranges in `😀 price + price` in reverse source order, with the relative path `src/café 价格.py`. The Rust test checks that importing CRLF input and exporting the two stops preserves byte ranges and the source version without carrying private notes or revision details. The Node probe sends the corresponding LF and CRLF payloads through a real clipboard, reads them back and runs the [extension parser](../../editors/vscode/locations.js). It verifies the exact UTF-16 selections and rejects stale content and split UTF-8 characters.

The matrix uses pbcopy and pbpaste on macOS, Windows Forms in an STA process on Windows and xclip on a private Xvfb display on Linux. It overwrites clipboard contents on disposable hosted machines only. Run the [clipboard workflow](../../.github/workflows/repowalk-clipboard.yml) on those runners. Never use a personal clipboard for this test.

## Linux desktop

[Native palette at e4a81f7](https://github.com/hassanraza-ai/repowalk/actions/runs/52914739482) passed on a private Xvfb display with Openbox, a new home directory and a generated Python project. The [script](native-palette.sh) checks the active window, sends Ctrl+K, types without clicking, then checks the exact system clipboard text after Ctrl+A and Ctrl+C. It dismisses the palette, resizes to 760×480 and checks a second keyboard invocation by pasting text, appending a suffix and copying it back. Alt+F4 must terminate the clean application successfully.

[Linux accessibility verification](https://github.com/hassanraza-ai/repowalk/actions/runs/52921658240) added a private D-Bus session to the X11 check. Before each copy, the [AT-SPI probe](check-accessibility.py) located a focused entry and verified its complete text. It matched `focusprobe` at the initial size and `pastedsuffix` at 760×480.

[Unsaved edits on Linux](https://github.com/hassanraza-ai/repowalk/actions/runs/52922797153) uses a [temporary source file](dirty-close.py). The test opens Edit, types a marker and sends Alt+F4. After **Keep editing**, it reads the marker from the editable field again. After a second Alt+F4 and **Discard edits and quit**, it requires a successful exit and checks that the file still has its original bytes.

[Destination selection](https://github.com/hassanraza-ai/repowalk/actions/runs/52923952327) checks the accessible name **Command palette** before both copies. At 760×480 the script uses Ctrl+K, types each destination command and presses Enter. After each jump, AT-SPI must expose all six destination names and identify exactly the requested one as active. The initial run exposed an unnamed input despite its visible placeholder. The explicit name now persists as text is entered.

## Windows and macOS desktop

[The desktop workflow](https://github.com/hassanraza-ai/repowalk/actions/runs/52918394396) passed on Windows 2025 and macOS 26 ARM64. A [test wrapper](../desktop/probe.rs) sends input through egui in a disposable build of the application. Each native window indexed a generated Python file, accepted palette input twice, dismissed the palette, reported a 760×480 viewport and exited successfully. The [build script](../desktop/run.py) restores the checkout before starting the binary.

The Windows and macOS probes bypass OS keystroke delivery. No job drives the Notebook and VS Code windows together or evaluates screen-reader speech, Windows or macOS dirty-document close prompts, physical displays or human usability.
