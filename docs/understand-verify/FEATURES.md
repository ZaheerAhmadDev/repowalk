# Explore a feature

Choose **Overview → Feature Explorer**. The scanner reads local files without starting the application. Groups come from the first meaningful segment of literal routes and request URLs. For example, a frontend fetch and a server handler can both use /api/v2/checkout. RepoWalk groups these under checkout. Methods, hosts and deployment boundaries can still differ.

Expand a group. Open the source link or choose **Follow journey**. Step through the request, route, callback and call evidence. A gap means that RepoWalk could not establish the next link. These steps follow the order of the evidence list. They are not a runtime recording.

Use **Assign feature** to give a path a local name, assign the same name to multiple paths to merge groups, or assign a different name to split a path out. **Reset group** restores the inferred name. This changes local desktop preferences only. Reopen the explorer after edits to refresh the scan.

The CLI uses the inferred names. Run `repowalk feature checkout .` or `repowalk feature "" .` for all literal paths. If no routes match, search for a symbol or look for dynamic registration. Source files larger than 2 MiB and unsupported syntax can leave gaps.
