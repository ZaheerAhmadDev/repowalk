# RepoWalk · From a repository to a single expression

Implementation plan · Baseline [5190f7a](https://github.com/hassanraza-ai/repowalk/tree/5190f7a) · [Progress and validation](HANDOFF.md)

**The promise** — Open unfamiliar code, figure out exactly why a line runs and what it changes, follow one value across files, then pick up where you left off. Every answer has a way back to the source. The entire core experience works offline.

The first audience is a developer reviewing a large change written by someone else or by an AI agent. The second is a developer learning an unfamiliar project or language. Both need to read the actual code and decide which details deserve attention.

## 1. The walkthrough I'd build first

Open [Atlas::go at line 88](https://github.com/hassanraza-ai/repowalk/blob/5190f7a/crates/gui/src/atlas/mod.rs#L84-L96). You're investigating why a new selection can appear without the connection to the previous node.

1. **Click the line number.** Highlight the three conditions on lines 85–87. The destination must differ, a cache must exist and its saved node and filters must match. Draw a bracket ending at line 90 so it's obvious which assignments fall outside the inner checks.
2. **Select `follow`.** Peek at [Map::follow](https://github.com/hassanraza-ai/repowalk/blob/5190f7a/crates/gui/src/atlas/spatial.rs#L34-L43) directly below the call. Pair each argument with its parameter. Show the evidence for the target, including [the type of the spatial field](https://github.com/hassanraza-ai/repowalk/blob/5190f7a/crates/gui/src/atlas/mod.rs#L41).
3. **Select `id`.** Follow the destination into `to` and then [Map::link's `next`](https://github.com/hassanraza-ai/repowalk/blob/5190f7a/crates/gui/src/atlas/spatial.rs#L45-L65). The parameter called `id` in that last method holds the old node. Highlighting every identical word would teach the wrong lesson.
4. **Try stale filters.** The hypothetical path skips line 88, resets the camera and still assigns the destination at line 93. Now try matching filters with no matching edge. This time `follow` runs, but neither lookup reaches `link`. Two plausible explanations for the same symptom are now distinguishable.
5. **Return.** One action restores the selected argument, scroll, folds and the map you came from. Pin the two conditions as a note for the next debugging session.

The [companion HTML](concept.html) demonstrates this interaction with three real methods, hand-written annotations and five illustrative scenarios. It does not analyze arbitrary repositories or run Rust. The remaining sections describe production work.

## 2. One place to read

Keep **Graph** as the wide view. Bring Text and Read together in **Code**. Inspector retains a compact preview with **Open here** and **Open beside**. A graph node, search result, health finding, test, diff or CLI deep link should land on the same source selection. Preserve old commands and shortcuts as aliases during migration.

| Area | While reading | On demand |
| --- | --- | --- |
| Left | File tree or outline with the active scope visible | Switch between source order, public API, state, entry points and tests. Filter within this file. |
| Center | Selectable source, stable line numbers, sticky enclosing signature, indentation guides | Fold a block, pin a caller above a callee, compare two ranges or expand a definition inline. |
| Right | One short answer tied to the selection | Follow a value, inspect exits, find evidence or compare a change. Escape dismisses it. |
| Bottom | A small trail of places intentionally visited | Expand the trail, branch from an earlier stop, save a reading list or resume one. |

Give source most of the width. On narrow windows, collapse the outline first and present details in a drawer. A distraction-free mode leaves just the source and the current scope. Keep editing available through an explicit Edit action using the same buffer. Preserve drafts on navigation and prompt before discarding them.

### Make a 2,000-line file approachable

- Offer a one-screen outline with actual ranges and a suggested starting point. Explain the choice, such as a visible export referenced by three routes. Allow several entry points and admit when no start is known.
- Use a thin file strip of labeled, proportional blocks for functions, types, tests and long gaps. Show the viewport and pinned regions. Clicking a block previews its signature before jumping. Offer plain source order at all times.
- Add a compact reading mode that folds imports, generated sections and repetitive declarations when requested. Each fold shows its range and hidden line count. Never hide a selected match, active guard or changed line without a visible indicator.
- Let people mark a range **Understood**, **Come back** or **Question**. Store notes locally against the source revision. Reopen at the exact passage. Mark a note for review when its anchor changes.

## 3. Make selection the primary interaction

Grow a selection from identifier to expression, statement, branch, function and file. Shrink it in reverse. Each step answers a different question. Handle multiple calls on one line, multiline expressions, comments, strings and shadowed variables. Ordinary text selection, copying and find must keep working.

| Selection | Useful answer | Visual treatment |
| --- | --- | --- |
| Token | Which binding is this? What does `*old` do here? | Definition, type if known, language-specific syntax hint and a link to the enclosing pattern. |
| Expression | Where do the inputs come from? What consumes the result? | Argument pairs and a compact transformation chain. Keep the source expression visible. |
| Statement | What must be true? What does this change? | A gutter bracket connecting guards, writes and the next reachable alternatives. |
| Function | What comes in, what can escape, what can fail? | Inputs, return sites, early exits, state writes, calls and associated tests. Each item jumps to evidence. |
| File | Which definitions connect it to the rest of the app? | Public surface, entry points, readers and external dependencies linked to the existing graph. |

Offer **Peek**, **Follow**, **Pin** and **Back** with keyboard equivalents and visible hints. Peek is temporary. Follow records a stop. Cursor movement and hover leave history alone. Give every action a keyboard route and a text label. Use restrained color, shapes and short fades, respect reduced motion and avoid reflow when highlighting a branch.

## 4. Three deeper ways to read

**Follow a value.** Trace backward to a parameter, assignment or external input and forward to uses, transformations, returns and writes. Separate reads from mutations. Show alternatives after branches and loops, label merges and stop at ambiguous aliasing or dispatch. Expand one hop at a time. Allow pinning two values to compare where they diverge. For a checkout handler, this should reveal whether a discounted amount or the original amount reaches the payment call.

**Compare paths.** Start with a list of exits and the conditions governing each. Selecting an exit dims unrelated statements and leaves conditions and relevant assignments legible. Later, allow assumptions on supported conditions and step through feasible paths. Ask for missing assumptions when needed. Label hypothetical steps explicitly. Import coverage for line hits and recorded traces for ordered events. Only display actual values when a recording contains them. Opening a repository must never execute project code.

**Review an AI change.** Start from a Git hunk. Align the old and new enclosing functions, identify changed guards, defaults, error handling, side effects and affected callers. A moved assignment outside a guard deserves special attention even if the line text is unchanged. Link to the smallest relevant tests and show which evidence is missing. Let reviewers queue hunks, record a question against a range and export a Markdown walkthrough with revision-pinned links. Show commit history as context without guessing intent.

## 5. Use numbers that help someone decide what to read

| Question | Show | Action |
| --- | --- | --- |
| Where can this function stop? | Explicit exits and known propagation sites by kind | Jump to each exit and its guards. |
| What could change outside it? | Distinct fields written, external calls identified and uncertain effects | Inspect the statement behind each claim. |
| Who relies on this? | Confirmed call sites, distinct callers and unresolved candidates separately | Preview the exact calling expression. |
| Is this path exercised? | Hits, misses and unmeasured lines for a named test run and revision | Compare with the selected branch. |
| What's changed since I last read it? | Changed ranges and outdated notes since the saved revision | Resume at the first changed passage. |

Show numbers only when relevant. Distinguish zero from missing data. Never infer branch coverage from line hits or treat a related test as proof that a path ran. Avoid a single opaque quality score.

## 6. Engineering order and release gates

Build in small end-to-end slices. Ship each once its checks pass. Begin with Rust for the worked example, extend the same interactions to TypeScript, JavaScript and Python, and publish a capability table by language. Every file gets basic reading and search even if deeper analysis is unavailable.

### A · Reliable source locations and navigation

- Introduce a shared selection with repository, revision or buffer version, path, byte range and enclosing symbol. Convert explicitly between UTF-8 bytes, displayed characters and line positions. Keep a small side index for call spans, receiver, argument ranges, evidence and candidate targets. Preserve existing serialized index compatibility.
- Fix the same-name resolution trap in `crates/core/src/resolve.rs`. Preview 4 attributed the call at line 88 to the same-file `Atlas::follow`. That method takes one explicit argument. The field receiver and three arguments lead to `Map::follow`. Reject incompatible targets and leave a match unresolved when proof is insufficient.
- Share navigation state across `text`, `read` and `atlas/inspector`. Preserve viewport, folds, active pane, map positions, camera, filters and pinned ranges. Invalidate outdated results after edits. Offer a fresh match or reopen the original version when a range moves ambiguously.

**Gate** — Regression fixtures cover the two methods, nested and same-line calls, duplicate names, Unicode, CRLF, dirty buffers and changed files. A ten-hop trip back to Graph restores the original selection and layout. No stale result appears as current.

### B · Ship the reader

Deliver the outline, sticky scope, expandable selections, inline peek, guard highlights, argument pairing, definition and usage jumps, and local history. Reuse the current editor, symbol index and graph where practical. Retire duplicate explanations only after the equivalent actions and keyboard routes work in Code.

**Gate** — Complete the line 88 walkthrough through step three and return, offline. A reader can identify both values called `id`, explain why the call may be skipped and locate the selection write without opening a second application.

### C · Trace values and review changes

Add bounded backward and forward tracing, function effects, path comparisons, revision-aware test evidence, semantic hunk review, notes and shareable reading trails. Start with direct calls, locals and explicit returns. Add field aliases, callbacks and asynchronous boundaries only with matching fixtures.

**Gate** — Test a TypeScript checkout with a renamed amount, a Python handler with early exits, and Rust code with shadowing and error propagation. An unresolved callback stops the trace. Moving a write across a guard is visible in review.

### D · Add optional explanations and recorded execution

Generate a compact evidence bundle for the selected range. Use the same bundle for deterministic summaries, a small local model or an opt-in API model. Include exact citations, unresolved points and a selectable level of detail. Preview and redact outgoing source. Keep model interpretations separate from verified facts. Import recorded runs with explicit revision matching and compare the first differing event between two runs.

**Gate** — The core walkthrough works with networking disabled and no model installed. External requests send only approved context. Missing or mismatched recordings cannot produce claims about what ran.

## 7. How I'd judge the release

Measure cold open, warm navigation, memory and input latency on a published test machine with a large repository and a 20,000-line file. Initial targets are a first readable viewport within one second of local file open, warm selection feedback within 50 ms and indexed peeks within 150 ms at the 95th percentile. Render visible rows, cancel obsolete work and keep indexing off the interaction path. These are proposed targets, not measured results.

Give five developers an unfamiliar change. Ask them to find the write, explain a skipped call, trace a renamed value, identify an unverified branch and return to the original expression. Compare correctness, time and lost-place events with today's build. Aim for at least four of five completing each task unaided and zero confidently incorrect jumps on the fixture suite.

**Keep out of the first release** — A new graph for every question, a permanent chat sidebar, animated simulations of unknown behavior, a full debugger, a new plugin system and additional global dashboards. The first release earns its place if a person can explain one difficult passage of code with confidence.
