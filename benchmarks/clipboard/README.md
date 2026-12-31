# Native input and Notebook transfer

[Clipboard matrix at dc485da](https://github.com/hassanraza-ai/repowalk/actions/runs/52916701408) passed on macOS 26 arm64, Ubuntu and Windows. [Workspace CI at 758fd47](https://github.com/hassanraza-ai/repowalk/actions/runs/52913319120) passed 671 tests with five ignored, including the desktop export fixture.

The tests use two ranges in `😀 price + price` in reverse source order, with the relative path `src/café 价格.py`. The Rust test checks that importing CRLF input and exporting the two stops preserves byte ranges and the source version without carrying private notes or revision details. The Node probe sends the corresponding LF and CRLF payloads through a real clipboard, reads them back and runs the [extension parser](../../editors/vscode/locations.js). It verifies the exact UTF-16 selections and rejects stale content and split UTF-8 characters.

The matrix uses pbcopy and pbpaste on macOS, Windows Forms in an STA process on Windows and xclip on a private Xvfb display on Linux. It overwrites clipboard contents on disposable hosted machines only. Run the [clipboard workflow](../../.github/workflows/repowalk-clipboard.yml) on those runners. Never use a personal clipboard for this test.

## Linux desktop

[Native palette at e4a81f7](https://github.com/hassanraza-ai/repowalk/actions/runs/52914739482) passed on a private Xvfb display with Openbox, a new home directory and a generated Python project. The [script](native-palette.sh) checks the active window, sends Ctrl+K, types without clicking, then checks the exact system clipboard text after Ctrl+A and Ctrl+C. It dismisses the palette, resizes to 760×480 and checks a second keyboard invocation by pasting text, appending a suffix and copying it back. Alt+F4 must terminate the clean application successfully.

These checks do not drive the Notebook and VS Code windows together. They do not cover native Windows or macOS GUI interaction, dirty-document close prompts, assistive technology, physical displays or human usability.
