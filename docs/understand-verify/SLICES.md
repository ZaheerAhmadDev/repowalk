# Follow a value in Code

Select a local identifier inside a function, open **Values**, then choose **Inputs**, **Uses** or **Both**. RepoWalk temporarily shows just the selected line, candidate value transfers and surrounding guards. The original line numbers stay visible. A question mark in the gutter identifies a guard.

```python
def pay(amount, ok):
    discount = amount * 2
    unrelated = amount + 1
    if ok:
        due = discount + 1
        receipt = save(due)
        return receipt
```

Select `due` on line 5. **Inputs** includes the parameter, discount and guard. **Uses** leads to the saved receipt and return. **Both** combines the two without expanding every other consumer of `amount`. Select a source line to inspect it in context, press Escape or choose **Show full source**. Existing folds survive unless they hide the destination.

The reader follows possible assignments in source order within one function. It shows the first line of each matching site. It does not prove which write reached a read, interpret a condition, cross a call boundary or fully resolve aliases, destructuring or loops. Use existing argument navigation to continue across a call. The reader flags parse errors and traversal limits. It examines up to 16,000 syntax nodes and follows at most 32 identifiers and 128 occurrences per direction, with smaller caps on individual transfers. It never edits or executes the project.

## Trace a value from the terminal

Save the example above as `checkout.py` and run these commands from the project root.

```sh
repowalk trace-value due --at checkout.py:5 --direction inputs
repowalk trace-value due --at checkout.py:5 --direction uses --json
```

The first lists lines 1, 2, 4 and 5. The second reports lines 4, 5, 6 and 7 with line 4 in `guards`. Omit `--direction` for both. The JSON `partial` flag signals a syntax or traversal limit. Even a complete traversal describes possible local dependencies only.

Use a project-relative path and a one-based line number. If a name appears twice on one line, pass `--column` with its one-based starting character, counting Unicode code points. Matches inside strings and comments are ignored. The optional final argument sets the project root. The command reads a single UTF-8 file up to 2 MiB and prints locations without source excerpts.

## Inspect local state

Select `cart` in `cart.items[key].cost = price`. **Values** identifies the field write on `cart` and leaves `key` and `price` as inputs. Direct compound updates such as `cart.tax += 2` read and write the field. A method call such as `cart.save()` is marked as a call with unknown mutation.

The list is in source order, including writes that may be skipped at runtime. Input slices include earlier direct writes through the selected binding. They do not establish the precise field value, track arbitrary aliases or infer changes made by the method body.

## Compare two slices

In the example above, select `discount` on line 2, choose **Values → Inputs** and **Keep as A for comparison**. The reader restores the full source so you can select `due` on line 5 and choose **Inputs** for B. Expand **A only**, **Shared** or **B only** to see the original lines and open any of them. The shared lines include the parameter and discount. Only B includes the guard and assignment on lines 4 and 5.

**Return to A** reselects the first identifier. **Clear A** discards the comparison. A stays in memory only for this file and buffer version. Changing files or editing the buffer clears it. A shared line can contain different expressions. Partial slices retain their warning.

## Follow a value into a function

Select `total` in a call such as `pay(total)`. In **Values**, choose **Trace parameter uses**. If the unique matching definition is `pay(amount)`, the reader opens `amount` and filters the target to its local uses, assignments and guards. A label identifies the caller, line and parameter pairing. **Back** returns to the selected argument. Choose **Follow argument** instead to inspect the parameter in the full source.

Each trace crosses one boundary. Repeat at the next call to continue. Only plain identifiers in direct positional arguments qualify. Expressions, uncertain receivers, multiple candidate definitions and unsupported parameter patterns cannot establish this mapping. If the target buffer changes between pairing and navigation, pair again. A static name match cannot prove which implementation ran.

## Trace a return from a call

Select a direct call in **Values** and choose **Trace return inputs**. For a unique compatible definition ending in a simple return such as `return total`, Code selects the final name and shows its local inputs. A final bare identifier in a Rust function also qualifies. Use **Back** to return to the caller.

This follows one possible source relationship. Multiple explicit returns, computed expressions and unresolved calls need manual inspection. Exceptions, implicit exits and runtime dispatch may change the result. For a simple direct assignment like `let bill = pay(total);`, choose **Trace uses in caller** to inspect later reads of `bill`. Back returns to the return expression. A changed or closed caller requires a fresh trace. Destructuring, wrappers and computed assignments are excluded.

## Object lifecycle

In **Code → Values**, select a local name and expand **Object lifecycle** when at least two events are available. Review the binding, direct field updates, argument passing, returns and potential cleanup calls with their local conditions. A method named close is a lead. It does not establish that a resource was released. The view follows source order between simple assignments, skips bindings over 150 occurrences and does not follow aliases or prove which branch ran.

## Follow an indexed read

Choose **Code → Values → Trace indexed value** at a saved identifier use. The file, line, byte column, trimmed snippet and unique indexed variable must match. The reference list works from the index. Python and JS/TS can also show inferred transfers through assignments, arguments, returns and supported storage calls. Follow a transfer and choose **Previous value** to go back. Refresh the index after edits, since a matching line does not establish that other files are unchanged.

## Compare writes across methods

Select a direct self or this field in Values and choose **Find writes to this field**. The result lists assignments and updates in methods of the same Python or JavaScript/TypeScript class or Rust impl block. Follow a source link to inspect a guard. The scan stops at 16,000 syntax nodes or 100 writes. This is a source-level comparison across methods. It cannot establish object identity or execution order.

Direct self and this calls can use a unique sibling declaration in a simple class. A TypeScript implements clause allows that check. Inheritance, union receivers and overload sets cannot establish a unique target by this rule. Check dynamic dispatch separately.
