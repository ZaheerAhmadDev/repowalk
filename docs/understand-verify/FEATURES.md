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

Use **Registration** in either view to isolate one route by file and line. The shared requests stay visible. Step, decision and exception controls skip other registrations. **Next route alternative** changes the focused registration. Choose **All routes** to restore the complete list.

## Compare recorded calls

Import a local **Runtime → Call trace** with the full indexed Git commit in the `revision` field. Each call identifies its repository-relative source file, one-based line and target definition ID. In **Follow journey → Possible sequence**, expand **Compare recorded calls**.

The separate list follows the imported order across the whole run. Repeated calls keep their event numbers. A uniquely matched event selects the corresponding step in the possible sequence. Use its source link to inspect the call.

- **Unmatched call** means the imported event has no unique indexed call edge.
- **No matching step in this journey** means the indexed edge is absent from this bounded journey.
- **Multiple possible steps** means more than one step references that edge, for example when two candidate handlers reach the same helper.

A missing or different indexed Git revision disables comparison. The run label and revision come from the imported file. A matching site alone cannot identify which request caused it. Unsaved edits and disk changes can differ from the indexed revision. Verify the source in Code before relying on it.

## Inspect another registration

When several routes share a URL, choose **Next route alternative** in **Possible sequence**. The selection jumps to the next route registration in discovery order and wraps to the first. Inspect the method and source before following a handler. The Registration menu can isolate one route. This navigation does not choose a runtime branch or filter recorded events.

## Compare requests by HTTP method

Select a route in **Follow journey**. When the same literal path has client requests, the detail compares explicit HTTP methods. For example, a POST registration alongside `axios.post`, `axios.get` and `fetch` shows one same, one different and one unknown. The counts refer to source sites, not traffic.

The scanner recognizes Axios GET, POST, PUT, PATCH, DELETE, HEAD and OPTIONS helpers. A plain `fetch` has unknown method here because options are not evaluated. Generic route registrations and Django paths without an explicit method remain unknown. Matching methods do not establish a shared host or a runtime connection. Different methods remain visible because framework fallbacks, middleware and proxies can change dispatch.

## Stop at a decision or exception

Use **Next decision** or **Next exception** in the evidence list or possible sequence. A button appears when there is a later matching step. Each jump selects the next site in discovery order, including sites under alternative handlers when All routes is selected. Follow the selected source link to inspect the condition, surrounding guards and exception handling.

The scan recognizes supported if statements and expressions, Python elif and raise statements, and JavaScript or TypeScript throw statements. It records location and syntax category without retaining expressions or exception messages. The scan budgets 50,000 control sites separately from other feature signals. Each journey remains limited to 160 steps and four downstream call levels.

An exception can be handled locally. An unresolved call is still a gap. Neither shows that a request failed. Error returns and implicit exceptions need separate investigation.

## Inspect a SQL schema

In Find evidence choose **Open SQL schema** and select a UTF-8 file up to 2 MiB inside the project. Pick a table. Follow an incoming or outgoing reference, use **Previous table** to retrace your steps, or select a declaration or reference line to open Code. The view stacks at narrow widths and shows the first 100 columns and relationships per section.

The CLI equivalent is `repowalk schema db.sql`. Both views read a single file without connecting to a database. The parser recognizes simple unquoted CREATE TABLE declarations with inline references and single or composite table-level foreign keys. It skips unsupported statements and can miss dialect-specific syntax. It cannot replay migrations or infer deployed state. Reopen after editing.

For example, `FOREIGN KEY (tenant, owner) REFERENCES users (org, id)` links `tenant` to `org` and `owner` to `id` as one relationship. The desktop browser follows the link only when one target table matches and both target columns exist. Missing local columns, repeated key identifiers and unequal list lengths cause the containing statement to be skipped. This view does not check uniqueness or database enforcement.

## Explore a condition

Select a supported decision in a journey. **Assume true** or **Assume false** temporarily hides local evidence in the opposite arm in both views. Select **Clear assumption** to restore the complete registration. The filter keeps the decision line, shared lines, downstream functions and imported events. Changing route or selecting an excluded recorded step clears the assumption. One assumption is active at a time.

## Follow outcomes and compare runs

**Next success response** and **Next error response** jump to literal HTTP 2xx or 4xx/5xx response calls in the visible evidence. The scanner recognizes selected Express response methods, Python status keywords and Go http.Error. **Next catch** visits handler boundaries. These are candidate sites, not proof that a response was delivered or an error caught.

Expand **Call details** on an indexed call to inspect its endpoints and confidence. Import two traces from the same indexed revision, then open **Compare recorded calls → Compare counts**. Only a unique step can receive a count change. The ordered recording remains separate. A missing event can reflect limited instrumentation.

## Group by handler

Switch to **By handler** to find paths that share a last named callback in one registration file. Different files, multiple callbacks for the same path and dynamic targets are not merged into a named group. Switch back to **By feature** to edit local labels.

The scanner also keeps possible same-file mounts for literal Express app.use or server.use and FastAPI app.include_router calls with a prefix keyword, using router or api as the receiver. It keeps the original registration and adds the combined path with its mount line. A second literal mount between api and router can also contribute a prefix. For example, `app.use('/v1', api)` and `api.use('/orders', router)` make `router.post('/pay', pay)` a possible POST `/v1/orders/pay`. The label shows both mount lines from root to leaf. A cycle alone cannot create a rooted path. Only the first 32 supported mounts per file are considered. These names may refer to different objects in nested scopes. Dynamic and cross-file mounts need manual investigation.

## Find routes that need test follow-up

Choose **Test gaps** to keep paths where the scan found no literal test request or at least one explicit route method lacks a matching request. For example, a test calling `client.get("/pay")` leaves the POST registration for that path open. Expand the test request sites to inspect the assertion at its source. The CLI feature report lists the same evidence.

Recognized test paths include tests directories, Python test filenames and JS spec or test suffixes. The scanner keeps literal Python client, self.client and test_client requests and supported fetch or Axios calls from those files separate from application traffic. A methodless request can suggest a path but cannot satisfy a specific HTTP verb. Matching paths in different services may be unrelated. These are static candidates. Only an independent execution report can show what ran.
