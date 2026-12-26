# Review a checkout change with RepoWalk

This walkthrough uses a small, intentionally flawed checkout project. It includes incomplete API examples, a duplicate definition and an illustrative trace. The trace is sample input. No checkout code or tests were executed. The screenshots show the native desktop interface.

Create a new folder outside this repository with Python 3 and Git, then open it with RepoWalk. The script refuses to overwrite an existing directory.

```sh
python3 scripts/review_demo.py ../review-example
cargo run --locked -p repowalk-gui -- ../review-example
```

## Start at the system

Overview identifies the main entry point, the largest components and links between them. The project purpose is unknown because the entry function lacks a documentation comment.

![Entry point and component traffic](assets/review/workspace.png)

## Ask a local question

In **Find evidence** expand **Example questions · offline**, choose **Who calls checkout?** and click **Find**. The result points to a specific definition.

![Local question and matching definition](assets/review/questions.png)

Choose **Used by**. The map and list show the API handler, the main program and the test. Open the inspector for source and use **Exact only** to check which links still qualify.

![Incoming calls and highlighted checkout function](assets/review/callers.png)

## Find the checkout path

Choose **Find evidence → Scan disk and find** with the input empty. Compare the TypeScript request with the Python route. They share a literal path. The scan also finds a click listener, a feature flag, an environment key, a table, a Django-style model and a query. The updated example has one additional class. Earlier screenshots may show the previous symbol count.

![Eight inferred references](assets/review/adapters.png)

Select **Follow** beside the request. Start with the click on line 7 in the TypeScript client. The Python handler reads a shipping zone, calls checkout, references the orders table and filters the Order model. Two definitions of `reserve` leave a gap. Check the method and deployment before concluding these services actually communicate.

![Possible checkout path with source links and unresolved calls](assets/review/journey.png)

Search for `checkout` to find the definition, static calls and related files. Select a result for source or use **Map** for the containing file.

![Checkout search results](assets/review/checkout.png)

## Trace a value across three files

Search for `postage` and select **Trace** beside `orders/checkout.py`. The value returned by the shipping function is assigned on line 10 and passed as argument 2 on line 11. The call into shipping is a name match. Check the source before trusting it.

![Postage passing through checkout between files](assets/review/value-links.png)

Select **From postage** beside the return. The initial assignment, adjustment and return in `shipping/quote.py` reference the same binding. **Reverse order** reads back from the return.

![Postage references](assets/review/trace.png)

Follow **To postage** back to checkout, then **To postage** beside argument 2. The final read uses the parameter in the returned receipt. This view cannot establish which branches ran.

![Receipt parameter and its caller](assets/review/receipt.png)

## Review the patch

Use **Today** on the Changes page or ask “What changed today?” to review local commits since midnight. Here the first commit contains the starting point. Five files changed on disk after that commit.

![Local history alongside uncommitted changes](assets/review/today.png)


Use **Review tour** to visit one group at a time. The five files are grouped into the project root, orders, shipping and possible tests. Use **Next group** to inspect the potential duplicate in orders.

![Guided review of root files](assets/review/tour-start.png)

In **Changes**, choose **Compare architecture**. The edited tree adds three source files. The API and test now both point to checkout. The duplicate definition leaves one formerly resolved link ambiguous, changing the count for stock from two to one. The center represents the same file on both sides. Drag or zoom either pane to move both.

![Aligned before and after dependency maps](assets/review/review-map.png)

Check **Consequences only**, then select the stock file. Only the link from checkout remains. **Open patch** takes you to the added definition.

![Changed links around stock](assets/review/review-focus.png)

Choose **File links** for the full comparison table. Open **Entry points and tests** to investigate an affected dependency.

![Project-wide architecture comparison](assets/review/project-map.png)

Select `main.py` in **Entry points and tests** to follow the two dependencies to stock. The first step shows a call on line 8. The second has only an import, so inspect the beginning of the file. **Review patch** opens the stock diff.

![Two-hop path with source from the selected comparison](assets/review/git-witness.png)

In **Changes**, select `shipping/quote.py` and **Before / after**. A new helper handles the international fee. The colors and labels distinguish changes from possible neighbors.

![Aligned shipping calls](assets/review/comparison.png)

Select `orders/stock.py` and **Source diff**. A second definition of `reserve` deserves attention. The warning is based on name counts.

![Duplicate definition and diff](assets/review/duplicate.png)

## Check consequences

Return to the quote file, choose **Explore file impact**, then **Path** for the possible test. Each hop shows how the link was resolved.

![Two-hop path from a test](assets/review/path.png)

Select **Inspector** and line 7 of `orders/checkout.py`. The map focuses the enclosing function. The 3× marker counts the three incoming static call sites.

![Source and dependency map](assets/review/symbol.png)

In the inspector choose **Impact → Tests only → Path**. The possible association is inferred from a test filename and a name-only call. The link opens the source.

![Inferred checkout test and its call path](assets/review/test-witness.png)

## Compare a run with static evidence

Focus `orders/checkout.py`. Choose **Runtime**, paste [the example JSON](example-trace.json) and select **Match trace**. Three sites match. Missing observations cannot establish that a branch is unreachable.

![Matched example trace](assets/review/runtime.png)

With the checkout function selected, open **Run** in the inspector. The example reports one incoming call from a test and two outgoing calls. Select a row to check its source.

![Reported test and three matched call sites](assets/review/run-details.png)

Choose the connection dot to `quote.py` to inspect the checkout call on line 10.

![Checkout source at the call site](assets/review/edge-source.png)

## Inspect line coverage

Open **Runtime → Line coverage** and paste [the illustrative LCOV records](example-coverage.info). Load coverage, select `shipping/quote.py` and choose **Inspector → Run**. This fixture reports zero hits for lines 10 and 13. Lines missing from the report have unknown coverage. No checkout code was executed.

![Example LCOV line measurements for test_checkout](assets/review/lcov.png)

## Keep a question beside the map

Select `quote_shipping` and open **Inspector → Ask**. The local explanation separates exact links from name matches and unknown behavior. You can inspect every linked site without a model.

![Offline reading suggestions and editable model preview](assets/review/ask-panel.png)

Select the checkout caller. The map moves but the draft stays on the shipping function. **Replace with current selection** starts a new draft. In hosted mode **Append neighboring definitions** adds names to the preview. Nothing is sent until you press the destination-specific Send button.

![Draft pinned while navigating to checkout](assets/review/ask-pin.png)

## Focus on a neighborhood

Choose **Canvas only** to give the map the available space. Drag the background to pan, scroll to zoom and click the percentage to fit. Use **Escape** to restore the panels. **Back** and **Forward** keep the camera and filters for each stop.

![Canvas-only view in the light theme](assets/review/canvas-light.png)

## Adjust reading size

The gear menu controls interface scale and motion. This view shows the desktop app reopened at 130% with reduced motion enabled.

![Restored display options](assets/review/display-restore.png)

Choose the light theme and **Summary**. At this width the sidebar hides when the inspector opens. The canvas shows two of three incoming neighbors. The list below includes all three.

![Summary and map at 130 percent scale in the light theme](assets/review/light-scale.png)

## Save your place

Pin a map in Atlas. **Saved** keeps project-specific filters and reading progress.

![Saved investigation](assets/review/saved.png)

Use **Health** to prioritize files by complexity and inspect configured rules.

![Health and hotspots](assets/review/health.png)

## Check a larger repository

Open RepoWalk’s own `crates` directory to see manifest-based groups. In this snapshot, all 216 links from core to GUI are by name. Inspect those matches before assuming an architectural dependency. Exact matches also use static resolution.

![RepoWalk package boundaries and exact versus name-only counts](assets/review/packages.png)

Scroll down for the suggested reading order and functions with many independent control-flow paths. Selecting a function focuses it in Atlas. Complexity alone cannot identify a business rule.

![Reading order and complexity on RepoWalk](assets/review/reading.png)

## Follow a request across two checkouts

Run `python3 scripts/services_demo.py ../store` with a new destination. Open the printed storefront directory in RepoWalk. In **Overview → Services** add the absolute path printed for orders, then choose **Scan commits**. Click either end to inspect its committed code. Both examples use the same literal path. Verify the HTTP method, host and any routing rules before treating a match as a dependency.

![Checkout request matched to the Python route with pinned source](assets/review/service-evidence.png)

**Changes → Timeline** shows how storefront grew from a single file to two cross-file links. Choose **Compare** on the newest row to inspect the change against the preceding snapshot.

![Three storefront snapshots with cross-file link counts](assets/review/timeline.png)

## Go from a class to a stored value

Open [examples/basket](../examples/basket). In Explore, choose **Drill down** on `totals.ts`, then `Basket`. Open its methods with **Drill down**, choose `save` and zoom past 160% or use the same button again. **Inspector** shows the function in the source. Ctrl+B hides the file pane.

![Zooming into Basket reveals both methods without opening a file](assets/review/basket-zoom.png)

![The save method with five bindings and its source selection](assets/review/basket-method.png)

**Trace total** shows how `subtotal` and `fee` contribute to the result. Follow `saved` to inspect the other direction. The link from line 6 to line 11 assumes the same local storage and matching key. The analysis cannot tell whether the write actually happened before the read.

![Two calculation inputs and a possible read of the stored total](assets/review/value-storage.png)

**Back to map** returns to the same selection. **Control flow** opens the method’s graph. The storage call and the return each have a source line.

![Control flow for the selected save method](assets/review/basket-control.png)
