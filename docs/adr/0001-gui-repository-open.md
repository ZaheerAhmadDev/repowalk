# 0001 · Own pending repository opens in one module

Accepted · 2026-12-06

Opening a destination in the desktop GUI has three states. The app is idle, learning a destination in the background, or waiting for the user to decide whether to discard unsaved edits. Previously a worker snapshot, destination path, and pending result lived in separate App fields. The poller inferred valid combinations from a completion flag and optional artifacts.

RepositoryOpen owns the pending destination and transitions. Progress is a snapshot for the overlay. A worker sends one success or failure through its result channel. Success carries an index and analysis together, with an optional warning for the existing index-only fallback. Starting over or cancelling drops the old receiver and prevents late adoption. The worker can still finish cache writes.

App owns the active workspace. It changes the active path, editor buffers, tabs, metrics, and session when the module yields an adoption or the user confirms discard. RepositoryOpen also owns the native folder picker result. It tracks one pending dialog result and releases the receiver on selection, cancellation, or disconnect. A direct open supersedes an older picker result. The shell forwards a chosen path through App::start_indexing. This gives the lifecycle a single owner and keeps editor and session policy in the shell.

The shell probes drive worker completion through the same result channel used in production, then exercise cancellation and discard through the GUI. A module test covers superseding an attempt and a disconnected worker. This seam removes the need for tests to synthesize partially completed worker snapshots.

Sharing Search row ordering between rendering and keyboard traversal was also considered. It has a separate user-facing selection contract.
