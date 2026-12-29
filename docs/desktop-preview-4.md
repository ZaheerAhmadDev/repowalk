# RepoWalk 2.1 preview 4

[Desktop release](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.4) · [GitHub Packages](https://github.com/users/hassanraza-ai/packages/container/package/repowalk-cli) · [Screenshot gallery](https://hassanraza-ai.github.io/repowalk/#workspace)

## Open the sample

Extract the entire archive for your platform. Launch **RepoWalk Desktop** on Linux, **RepoWalk Desktop.exe** on Windows or **RepoWalk.app** on macOS. Choose the included `sample` folder. The first screen lists six files and two entry points.

![Overview from the downloaded Linux build showing the bundled sample](../site/media/preview4/sample.webp)

Choose **Explore dependencies** to start at `tool.py`, or try the [sample import cycle](desktop-walkthrough.md#try-the-bundled-sample). For a larger project, [expand two callers in Flask](spatial-map.md). The [container guide](cli-container.md) covers running the same CLI offline.

## Verify the download

Save the archive and the matching `.sha256` file in the same folder. Run the command for your platform there. On Windows, compare the printed SHA-256 to the first value in the checksum file.

| Platform | Command |
| --- | --- |
| Linux | `sha256sum -c RepoWalk-linux-x86_64.tar.gz.sha256` |
| Windows PowerShell | `Get-FileHash .\RepoWalk-windows-x86_64.zip -Algorithm SHA256` |
| macOS | `shasum -a 256 -c RepoWalk-macos-universal.tar.gz.sha256` |

The Mac archive supports Intel and Apple silicon. These preview builds have no verified publisher signature or Apple notarization.

## Release checks

Source [`e89772e`](https://github.com/hassanraza-ai/repowalk/commit/e89772e7d6c69b29f4ad1c34a3221e51e27ea6bf) passed 559 Rust tests with four ignored, 23 board tests, formatting and offline Clippy checks.

- [x] Match the Cargo workspace version and changelog to `desktop-v2.1.0-preview.4`. Run the offline checks.
- [ ] Open a draft, push the annotated tag and verify Linux x86-64, Windows x86-64 and universal macOS archives against their SHA-256 files before publishing.
- [x] Bring the CLI container workflow onto main. Pin the new Linux archive by checksum, publish to GHCR and verify both the version and latest.
- [ ] Refresh the README, Pages screenshots, install instructions and direct links. Verify the public site, package and downloads.
