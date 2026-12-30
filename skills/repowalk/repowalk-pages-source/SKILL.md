---
name: repowalk-pages-source
description: Use when diagnosing Pages environment rejections, publishing branch snapshots, or checking whether the live site matches main.
---

# Verify the Pages source

1. Read the target fork's Pages settings, environment branch policies and the failed check's annotations. A job with no steps can be rejected before checkout.
2. For the branch-backed fork, the published tree is the root of `gh-pages`. Keep `site/index.html` and `site/.nojekyll` tracked. Use the single publisher in `.github/workflows/deploy-pages.yml` on main. A manual dispatch can request a rebuild of an unchanged tree.
3. Keep the previous published commit as the parent and push normally. A concurrent update should reject the push. Inspect it before retrying. The automation requests a Pages build explicitly because a workflow token push alone does not start one.
4. Fetch both branches and run `git diff --exit-code origin/main:site origin/gh-pages^{tree}`. Confirm the latest Pages build commit equals `git rev-parse origin/gh-pages`, its status is built, and the Pages deployment run passed.
5. Compare a changed asset from the public site against the tracked bytes. Use the published commit in a fresh query parameter to distinguish a cached response from a stale deployment.
