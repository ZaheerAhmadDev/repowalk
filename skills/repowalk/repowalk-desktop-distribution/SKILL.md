---
name: repowalk-desktop-distribution
description: Use when shipping desktop previews, refreshing GitHub Packages from the Linux archive and synchronizing Pages with the public assets.
---

# Verify one desktop release across GitHub

- On a fork, explicitly pass the fork to `gh ... -R owner/repo`. Check the target SHA and workspace version before creating a draft. Draft the release first, then push the matching annotated `desktop-v*` tag. The attachment jobs require a draft.
- Read the release assets through `gh api repos/OWNER/REPO/releases/ID` for their digests and exact byte sizes. Download the archives and checksum files. Check the SHA-256 of both against the API, verify the checksum contents and inspect the actual executable architectures and bundled sample.
- The Mac recovery branch `universal/desktop-v*` builds the tag using Apple silicon runners. Confirm both slices, signature verification and the extracted sample run before manually attaching its artifact. Check for an existing attachment first.
- Update the pinned tag, revision and Linux SHA-256 in `packaging/cli/build.sh`. Publishing from main uses the matching Linux workflow artifact or public release. Verify the anonymous manifests for the version tag and `latest` and compare the CLI in the image to the released binary.
- Check the release is public and all six URLs work before promoting new links. Update the README, gallery, sizes, guide and container example together. Verify the Pages source tree equals `main:site`, then fetch the public HTML and new media. Check gallery navigation, copy controls and narrow screens.
