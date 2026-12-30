# RepoWalk Local for VS Code

Build the GUI and CLI from this branch. Set `repowalk.gui` and `repowalk.cli` in VS Code user settings to their absolute executable paths. Start an Extension Development Host from the checkout with `code --extensionDevelopmentPath="$PWD/editors/vscode" .` and open a saved file in a trusted local project.

Run a **RepoWalk** command from the command palette.

- **Open Current Line** starts the desktop reader at the active line of the saved indexed file.
- **Explain Symbol and Calls** uses the selected identifier or word under the cursor. Check the reported definition when names repeat.
- **Trace Selected Value** follows one local identifier at its exact file, line and character column. Select the identifier itself when a line repeats a name.
- **Show Outgoing Call Flow** requests the CLI's Markdown wave report for that name.
- **Review Working Tree** compares disk contents with HEAD.

Reports open as plain text beside the editor. Unsaved changes in other files are excluded. Reports stop at 60 seconds or 4 MiB of output. The CLI can populate its usual local cache. Remote windows and files resolving outside the active workspace folder are unsupported.

This development extension does not explain arbitrary ranges or provide a return link from RepoWalk. No marketplace installation is required.

Run `node --test editors/vscode/extension.test.js` from the checkout root to check command arguments and refusal paths with a mocked editor.
