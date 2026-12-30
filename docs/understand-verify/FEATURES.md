# Explore a feature

Choose **Overview → Feature Explorer**. The scanner reads local files without starting the application. Groups come from the first meaningful segment of literal routes and request URLs. For example, a frontend fetch and a server handler can both use /api/v2/checkout. RepoWalk groups these under checkout. Methods, hosts and deployment boundaries can still differ.

Expand a group. Open the source link or choose **Follow journey**. Step through the request, route, callback and call evidence. A gap means that RepoWalk could not establish the next link. These steps follow the order of the evidence list. They are not a runtime recording.

Use **Assign feature** to give a path a local name, assign the same name to multiple paths to merge groups, or assign a different name to split a path out. **Reset group** restores the inferred name. This changes local desktop preferences only. Reopen the explorer after edits to refresh the scan.

The CLI uses the inferred names. Run `repowalk feature checkout .` or `repowalk feature "" .` for all literal paths. If no routes match, search for a symbol or look for dynamic registration. Source files larger than 2 MiB and unsupported syntax can leave gaps.

## Framework examples

- In Python, a direct `path("buy/", pay, name="checkout")` in a `urlpatterns` list or tuple suggests `/buy/`. Only the view argument is a handler candidate. Imported references such as `views.pay`, nested includes and dynamic expressions stay unresolved. Prefixes from parent URL configurations are unknown.
- In Go, `http.HandleFunc("POST /buy/", Pay)` retains the verb and groups with requests for `/buy/`. A matching path alone does not establish that the method, host or deployment matches. Host-qualified patterns and query strings are excluded.

The journey follows a callback only when the registering file has a unique definition for that name. The scanner never imports the application or starts its server.

## Read a possible sequence

In **Follow journey**, choose **Possible sequence**. Each row shows one interaction inferred from source. Read the arrow across the Client, HTTP, Router, Code and Data lanes. A loop stays within a lane. A question mark means the destination is unresolved. At narrow widths, the text beside each step carries the same information.

Select an arrow or its label to inspect the step. **Previous step** and **Next step** follow discovery order. The source link above the diagram opens the corresponding file and line. Switching to **Evidence list** keeps your position.

A path can have several requests and candidate routes. Rows next to each other may be alternatives. For example, GET and POST handlers can share a URL. Arrows describe references and do not establish data flow, execution order or an observed request.
