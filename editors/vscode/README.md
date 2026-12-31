# RepoWalk Local for VS Code

Build the GUI and CLI from this branch. Set `repowalk.gui` and `repowalk.cli` in VS Code user settings to their absolute executable paths. Start an Extension Development Host from the checkout with `code --extensionDevelopmentPath="$PWD/editors/vscode" .` and open a saved file in a trusted local project.

Run a **RepoWalk** command from the command palette.

- **Open Current Line** starts the desktop reader at the active line of the saved indexed file.
- **Explain Symbol and Calls** uses the selected identifier or word under the cursor. Check the reported definition when names repeat.
- **Trace Selected Value** follows one local identifier at its exact file, line and character column. Select the identifier itself when a line repeats a name.
- **Show Outgoing Call Flow** requests the CLI's Markdown wave report for that name.
- **Review Working Tree** compares disk contents with HEAD.

Reports open as plain text beside the editor. Unsaved changes in other files are excluded. Reports stop at 60 seconds or 4 MiB of output. The CLI can populate its usual local cache. Remote windows and files resolving outside the active workspace folder are unsupported.

### Return to a reading stop

In RepoWalk, use **Notebook → Share reading locations → Prepare locations → Copy locations**. In VS Code, activate a file in the matching trusted workspace folder. Run **RepoWalk: Open Copied Reading Location**. Only this command reads the clipboard. Pick a path from the ordered list to open its selection. The command uses the local workspace directly, so it needs no binary setting.

The file must match the saved version, including line endings, and be at most 2 MiB. Changed buffers, invalid UTF-8 boundaries and paths resolving outside the folder are rejected. If a file uses a different encoding or a byte order mark, its editor text may differ from the saved bytes.

Arbitrary range explanation is still pending. No marketplace installation is required.

Run `node --test editors/vscode/extension.test.js editors/vscode/locations.test.js` from the checkout root to check command arguments and refusal paths with a mocked editor.

Select a range in a saved function and run **RepoWalk: Explain Selected Code**. The local CLI describes the first nonblank token, enclosing conditions at that point and up to 40 effects beginning in the selection. Nested functions have separate scopes. Use a CLI built from the same source. For example, `repowalk explain-selection --at shop.py:3 --column 5 --end 6:1 .` starts at the fifth character on line three and stops before line six. Columns count Unicode scalar values, starting at one.

## Optional language servers

**RepoWalk: Inspect with Installed Language Providers** asks which lookup to run for the current project each time. Choose definitions, type definitions, implementations, references or signature help (including overloads). A provider can be backed by an installed language server. Only choose a provider action if you trust the workspace, installed extensions and their network behavior. Cancel to make no request.

The command checks up to 100 results and only opens local project files up to 2 MiB. Provider results are separate from the parser index. The other commands still work without a language server.

### Live TypeScript check

The optional host test uses the bundled TypeScript extension, opens a real definition and invokes **Explain Selected Code** with the local CLI. The pickers and clipboard input are scripted. The test opens a Notebook range on line 4 without changing your system clipboard. On Linux, build the CLI, then use a disposable profile and project on a desktop or Xvfb display. The example runs only the four generated lines through static analysis. The isolated test process treats its new fixture as trusted. Do not substitute an existing project or user profile.

```bash
cargo build --locked -p repowalk-cli
work=$(mktemp -d)
mkdir -p "$work/project" "$work/profile/User" "$work/extensions"
printf 'function twice(x: number) {\n  return x * 2\n}\nconst output = twice(21)\n' > "$work/project/sample.ts"
node -p 'JSON.stringify({"repowalk.cli":require("path").resolve("target/debug/repowalk")})' > "$work/profile/User/settings.json"
code --disable-workspace-trust --skip-welcome --skip-release-notes \
  --user-data-dir="$work/profile" --extensions-dir="$work/extensions" \
  --extensionDevelopmentPath="$PWD/editors/vscode" \
  --extensionTestsPath="$PWD/editors/vscode/host.js" "$work/project"
```

Look for `RepoWalk live definition and selection passed` in the extension test log. A process exit alone is insufficient. Normal use still requires workspace trust and explicit provider selection.
