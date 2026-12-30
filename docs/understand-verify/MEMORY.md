# Return to a reading trail

In **Code → Trail**, save an **Understood**, **Question** or **Come back** stop. The Notebook counts those explicit choices. Repeated stops count separately. Visiting a file never sets a reading status.

In **Notebook**, choose **Check saved files on disk**. The check compares the version of each saved buffer against the current file on disk. It runs in the background and keeps the results only in memory for the open project. Recheck after making changes.

- **File changed** means that at least some content in the file differs. The selected lines may still be intact. Open the stop to review the original location.
- **Missing on disk** means that the path no longer resolves. **Missing from the index** refers to the most recent indexing pass.
- **Not checked** covers unreadable or non-UTF-8 files, paths outside the repository and scan limits. The check reads at most 128 distinct paths in sorted order, up to 2 MiB each.

The check excludes unsaved edits. A stop originally saved from a dirty buffer may differ from disk immediately. The check does not rewrite notes, refresh old anchors, save files or change your reading status.
