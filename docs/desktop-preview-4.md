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

- [x] The workspace and packaged CLI report `2.1.0-preview.4`. The [source tag](https://github.com/hassanraza-ai/repowalk/tree/desktop-v2.1.0-preview.4) is shared by all three archives.
- [x] [Linux and Windows](https://github.com/hassanraza-ai/repowalk/actions/runs/52556612916) passed their native package and sample checks. The original Mac job could not acquire an Intel runner. The [recovery build](https://github.com/hassanraza-ai/repowalk/actions/runs/52586085523) reused the tagged Apple silicon artifact, built the Intel slice and checked both executables, the app signature and the extracted CLI on macOS. The [attachment job](https://github.com/hassanraza-ai/repowalk/actions/runs/52586273790) verified the combined archive before adding the Mac files.
- [x] All six public assets matched GitHub's recorded SHA-256 digests. The three downloaded archives also matched their checksum files. The Linux desktop screenshot above comes from the extracted download.
- [x] The [container workflow](https://github.com/hassanraza-ai/repowalk/actions/runs/52557843232) runs on main. Anonymous pulls for the preview tag and latest resolved to the same digest. The image CLI matched the Linux archive byte for byte.
- [x] [Pages deployment](https://github.com/hassanraza-ai/repowalk/actions/runs/52589105263) published the tracked site. All 24 gallery screenshots, six HTML documents, the main stylesheet and JavaScript matched the public copies. The README and site point to the same six release assets.
