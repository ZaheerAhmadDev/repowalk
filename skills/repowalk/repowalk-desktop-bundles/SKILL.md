---
name: repowalk-desktop-bundles
description: Use when producing or checking portable desktop archives, macOS app bundles and checksums for the RepoWalk GUI and CLI.
---

# Portable desktop bundles

Build from a clean checkout of one commit. The GUI and CLI must come from the same build.

1. Use `cargo build --locked --release -p repowalk-gui -p repowalk-cli` on each target system. Run `python scripts/package-desktop.py` at the repository root. The script extracts its own archive, checks the executables and runs the packaged CLI against the sample on native builds.
2. Check the artifact names against the runner architecture. Linux and macOS use tar archives so executable bits survive extraction. The Mac workflow saves the two architectures as independent artifacts before creating one universal bundle. After downloading artifacts, restore executable permissions with `chmod +x` on the combined binaries before signing. Retry failed jobs while the individual builds are still available. Run `lipo "$binary" -verify_arch arm64 x86_64` for each executable. The input path must precede the list of architectures. Check the bundle executable against Info.plist and run `codesign --verify --deep --strict RepoWalk.app`. An ad hoc signature does not establish publisher identity.
3. Use a fresh extraction with spaces in its path. Open the sample in the GUI, then open Explore → Graph. Follow a link, go back and open source. Verify that the app can switch to a different repository. Record which platforms received this interactive test separately from CLI verification.
4. For an authorized preview, create a draft with the intended tag and commit SHA in the intended repository. Push that same new `desktop-v*` tag to trigger the desktop workflow. A manual workflow run only produces CI artifacts.
5. Inspect all workflow results and the draft asset list. Verify each archive against its adjacent SHA-256 file. A source archive or a temporary CI artifact is not a desktop download. Only publish after confirming the tag, build identity and package names. Document signing status and any missing target.
