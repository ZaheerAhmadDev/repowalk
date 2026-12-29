---
name: repowalk-release-media
description: Use when updating the Flask walkthrough, paired launch cuts or their GitHub Pages deployment.
---

# Release video checks

- Reproduce the Flask investigation with the commands in site/tutorial.html, including the pinned tag and pytest version. Set PYTHONPATH to src from the Flask root. Confirm the profile contains tests/test_basic.py line 604 and src/flask/helpers.py line 352.
- Use the first and second LCOV extracts for lines 383–391. Only 388 and 391 should switch from zero to one. Keep the full source paths and Flask license. Label supplementary examples separately.
- Compose portrait and landscape shots independently. Keep matching scene times and equal duration so the page can switch formats at the same playback position. Keep a shared English caption file. Test a switch during playback and a late chapter seek on a server supporting byte ranges.
- Check all three exports with ffprobe. The launch cuts should each be 1800 frames at 30 fps. Check the tutorial's embedded chapter count against the site buttons. Keep checkout.html available for the earlier bilingual lesson.
- The published branch has the contents of site/ at its root. On an authorized release, check for remote changes, update main and fast-forward gh-pages from its existing tip with that same site tree. Check the deployment commit and compare downloaded bytes before reporting success.
