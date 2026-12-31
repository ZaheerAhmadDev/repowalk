# Desktop Preview 6

[Download Preview 6](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.6) from the fork. The checks below apply to [5779d34](https://github.com/hassanraza-ai/repowalk/commit/5779d340a2fca68bf560ee101425a1dde72f5ab5) only. The newer SQL browser, PR import in the desktop and selection inspector require a later source build.

![Packaged Linux desktop showing the candidate definition of b_fn in the sample project](../../site/media/preview6/call.webp)

Open the included sample and choose Code. On line 7 of a.rs select the call to b_fn, inspect the proposed target in b.rs and use Back to return to the caller.

## Verification

[All eight packaging jobs](https://github.com/hassanraza-ai/repowalk/actions/runs/52900500282) and [Rust Audit](https://github.com/hassanraza-ai/repowalk/actions/runs/52900500220) passed. Each runner tested its extracted CLI with the sample. The universal job verified both Mac slices and the ad hoc signature. All six public URLs returned HTTP 200 after publication. Each downloaded archive and checksum file matched the GitHub API digest and size. The three checksum files verified the matching archives.

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Linux x86-64 | 17921469 | `06418b7e91493caf6710ba4d0ca686500887323d5f85bd9ae1827c3efadf4610` |
| Windows x86-64 | 13452680 | `8e2f39edc6f09ed74aecac6c26951f3af8e3d233d9878c889039c86f8af0ef92` |
| macOS universal | 28954381 | `7035f0e5941eea1466be97ce595782a4541df0d6cd6e5e80b565d56e337bcec6` |

The Linux desktop opened the bundled sample under Xvfb and rendered the selected call shown above. The Windows ZIP passed CRC checks and both programs are 64-bit PE executables. Both Mac programs contain Intel and Apple silicon code. Windows and macOS GUI interactions remain untested here. The Mac app is not notarized. Preview 5 remains unpublished because it predates the dependency fixes.

### Recovery check

A disposable Linux download truncated to 1 KiB failed the published SHA-256 check. Replacing that copy with the original verified release archive passed. After extracting into a fresh directory, the bundled CLI mapped the sample with six source files, 75 lines and two entry points. If verification fails, discard the damaged download, fetch both assets from the same tag again and verify before extracting. This drill did not modify the hosted release.
