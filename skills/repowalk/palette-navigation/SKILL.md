---
name: palette-navigation
description: Use when adding searchable source destinations or changing Ctrl+K activation in the desktop shell.
---

Keep command filtering separate from ranked source lookup. Commands can depend on selection every frame. Source rows reuse `sidebar::search::query_rows` and can be cached for a trimmed query until the project index changes. Clear cached source rows when the palette closes or an index is adopted.

Use `Row::selection` to carry the symbol ID or full file path into `App::select`. Show path and line for same-named symbols. The core search contract uses line zero for a file. Looking up every target by spelling can turn a file into a symbol.

Exercise the actual modal with `cargo test --locked -p repowalk-gui palette_`. Check duplicate names, keyboard movement, focused input, source line and the sidebar's independent query and regex setting. Preserve command-only results for empty input and avoid activating a blank query.
