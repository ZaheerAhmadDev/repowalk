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
