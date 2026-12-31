# Return to a reading trail

In **Code → Trail**, save an **Understood**, **Question** or **Come back** stop. The Notebook counts those explicit choices. Repeated stops count separately. Visiting a file never sets a reading status.

Write a note before choosing **Decision** or **Explanation** in **Code → Trail**. These labels record your own reasoning at the selected source location. No explanation is generated automatically.

In **Notebook**, choose **Check saved files on disk**. The check compares the version of each saved buffer against the current file on disk. It runs in the background and keeps the results only in memory for the open project. Recheck after making changes. A warning counts decisions and explanations attached to changed or missing files. Review the note against the current source before relying on it. A file change alone does not prove the reasoning is obsolete. Unreadable or unchecked files remain unknown.

- **File changed** means that at least some content in the file differs. The selected lines may still be intact. Open the stop to review the original location.
- **Missing on disk** means that the path no longer resolves. **Missing from the index** refers to the most recent indexing pass.
- **Not checked** covers unreadable or non-UTF-8 files, paths outside the repository and scan limits. The check reads at most 128 distinct paths in sorted order, up to 2 MiB each.

The check excludes unsaved edits. A stop originally saved from a dirty buffer may differ from disk immediately. The check does not rewrite notes, refresh old anchors, save files or change your reading status.

## Share reading locations

Arrange the stops in **Notebook** with **Earlier** and **Later**. Open **Share reading locations**, choose **Prepare locations** and inspect the preview. Remove any rows that reveal sensitive paths. **Copy locations** copies the versioned text to the clipboard. It includes relative paths, buffer version stamps and byte offsets. It omits source, personal notes, revision claims and reading status. **Copy Markdown walkthrough** is separate and includes notes.

To follow a trail, open the corresponding indexed project, save or resolve any edits to the listed files, then paste the text into **Share reading locations** and choose **Validate and append**. The check runs in the background. Successful imports append the ordered locations as **Come back** stops. Repeated locations remain separate. Existing stops are untouched. Expanded syntax levels are reset to the original anchor. The recipient can add their own notes.

The format supports 1–32 stops and up to 32 KiB of text. Use forward slashes in paths. Each file must resolve inside the project, match its saved buffer stamp and have valid UTF-8 boundaries at both offsets. The check reads up to 2 MiB per unique file and 8 MiB total. If any stop fails, nothing is appended. Check for unsaved changes, an outdated index or a different checkout. The stamp detects accidental changes and cannot authenticate a sender.

To reopen one stop in VS Code, use [Open Copied Reading Location](../../editors/vscode/README.md#return-to-a-reading-stop) after copying the portable list.

## Share the current line

In the selection inspector use **Copy GitHub link** to build a line link for the indexed commit and local GitHub origin. RepoWalk checks the saved file and any open editor buffer against the commit. If those differ, use **Copy location** instead. The lookup is local and cannot determine whether origin contains the commit. Check the named remote before sharing. Walkthrough exports now include the Git project prefix when you open a nested directory.
