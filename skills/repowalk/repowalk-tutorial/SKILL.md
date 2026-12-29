---
name: repowalk-tutorial
description: Use when reproducing or updating the bilingual checkout lab, chapter markers, captions or coverage visuals.
---

# Reproduce the checkout tutorial

Use the commands in [the checkout lab](../../../docs/checkout-lab.md) in a fresh sibling folder. Keep the original review fixture static. The tutorial generator retains the working stock implementation and adds a price assertion. Run only the isolated checkout tests. The API and TypeScript stubs are for indexing.

- Check for 75% in shipping/quote.py with lines 10, 13 and 17 missed. Export only that file so Load coverage stays visible in the paste dialog.
- Add the international test, check 865 cents and confirm 92% with line 10 still missed. Capture the same Run inspector before and after.
- Keep chapter start times in site/tutorial.html aligned with the embedded chapters. Use both WebVTT tracks for browser playback and both embedded subtitle tracks for downloaded copies. Keep the narration music-free.
- Serve site/ with byte range support. In Chromium, seek directly to a late chapter before the video finishes loading, switch to Urdu, then check the player at a phone width. Confirm the site uses relative asset URLs for project Pages.
- Inspect the downloadable file with the following command.

```sh
ffprobe -v error -show_streams -show_chapters site/media/RepoWalk-Tutorial.mp4
```
