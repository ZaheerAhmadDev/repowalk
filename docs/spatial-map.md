# Graph labels and Inspector map continuity

Base `c30a5b3`. Task `RW-SPATIAL`.

- [x] Replace the graph adapter's generated node numbers with the indexed symbol, file or module name. Check full captions after graph updates and zoom.
- [ ] Preserve Inspector node positions and evidence edges as callers and callees are expanded. Add new nodes beside the selected node, reuse existing nodes across branches and cycles, and keep Back and Forward on the same map.
- [ ] Support panning, zooming, fitting and an explicit restart. Bound the scene, keep large neighbor lists accessible and invalidate stale evidence on filter or repository changes.
- [ ] Check the caller-first interaction, expanded-map navigation, and real desktop rendering. Run formatting, workspace tests and Clippy.
