---
name: desktop-timing
description: Use when timing indexed file opens, warm selections or definition previews in the headless desktop shell.
---

Start from the pinned source and the [desktop scale command](../../../docs/understand-verify/DESKTOP-SCALE.md). Record the exact revision, toolchain, host limits, profile and competing work. Isolate a long run in a detached worktree so later agent pushes cannot change the code behind the timing.

1. Build the GUI test executable once. Read its path from Cargo's JSON. Run the binary as the measuring driver's only child so compiler memory stays outside the peak.
2. Use the production index and a fresh generated directory per size. Verify line and symbol counts. Separate index time from the first app frame and from availability of a parsed target. Large source files can parse in the background.
3. Check the destination file and line after each jump. A jump can select an assignment, so select the callee before starting a preview timer. Require the exact source excerpt to appear after the action. A successful process with zero matching tests is a failed measurement.
4. Report the sample count and ordered percentile. Keep startup, desktop frame time, renderer presentation, resident lookup and CLI timing separate. A headless frame cannot establish GPU frame rate or user task completion.
