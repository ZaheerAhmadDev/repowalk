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

The Windows and macOS probes bypass OS keystroke delivery. The probes do not evaluate screen-reader speech, Windows or macOS dirty-document close prompts, physical displays or human usability.

## Live Notebook to VS Code transfer

[Linux integration run](https://github.com/hassanraza-ai/repowalk/actions/runs/52925554704) used the built desktop application and VS Code 1.151.1 on a private Xvfb display. The [driver](notebook-editor.py) opens a generated TypeScript project, pastes one versioned stop into Notebook and chooses **Validate and append**. After the application confirms the import, the driver replaces the clipboard with a sentinel before choosing **Prepare locations** and **Copy locations**.

The [extension host test](editor-host.cjs) checks the complete native clipboard payload, starts at the top of the file, invokes `repowalk.location` and accepts the single picker entry. It must select the second occurrence of `twice` on line 4, at UTF-16 offsets 15 through 20 (end exclusive). A declaration jump to line 1 fails.

Run only via the [isolated hosted workflow](../../.github/workflows/repowalk-notebook-editor.yml). The temporary VS Code profile treats the newly generated fixture as trusted. Never substitute an existing profile or a personal repository. This test covers Linux and one stop. It does not measure human completion time or other editor hosts.

## Minimum-window visual review

On the isolated hosted Linux display, the [initial review](https://github.com/hassanraza-ai/repowalk/actions/runs/52926243484) showed Code detail tabs over source lines at 760×480 in both themes. Short, narrow Code views now stack source and details inside a vertical scroll area. The [repeat review](https://github.com/hassanraza-ai/repowalk/actions/runs/52927055369) showed the selected lines clear of the tabs. A [wheel check](https://github.com/hassanraza-ai/repowalk/actions/runs/52927589220) reached Nearby effects and the line 2 return.

The six destination labels and active destination fit in both themes. Overview actions wrap. Explore has little vertical map space, and hover tips temporarily cover nearby content in Explore and Health. Review showed the expected Git hint for the generated folder. Notebook showed its empty state. The dark palette had a visible caret and focus outline. These observations cover one short Python file at one scale. Large projects, other desktop systems and spoken feedback need separate checks.

Captures are off by default. For a hosted manual run of the native palette workflow with this branch's workflow definition available, enable `capture_demo`. Decode the base64 PNG between each matching `BEGIN-DEMO-` and `END-DEMO-` marker after removing log timestamps. Only use the disposable display and generated fixture. The workflow checks behavior automatically. Image review is manual.
