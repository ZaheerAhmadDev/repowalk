# Desktop Preview 5 package check

Verified on 2026-12-30 against the fork. The tag `desktop-v2.1.0-preview.5` resolved to [85c1595](https://github.com/hassanraza-ai/repowalk/commit/85c159524ed9fef194ca9f2537bf9c4204eb2dd2). The [packaging workflow](https://github.com/hassanraza-ai/repowalk/actions/runs/52763064187) used that same commit. All eight jobs succeeded.

Each attachment job ran `sha256sum --check ./*.sha256` and reported `OK` for its archive before upload. The draft had three uploaded archives and one matching checksum file per archive. These are GitHub's recorded archive digests.

| Archive and verification job | Bytes | SHA-256 |
| --- | ---: | --- |
| [RepoWalk-linux-x86_64.tar.gz](https://github.com/hassanraza-ai/repowalk/actions/runs/52763064187/job/163311868262) | 17439171 | `d55b7d2d1da36e209b8e61fcd6267b109f74dbf80871244e355e897d5481cb02` |
| [RepoWalk-macos-universal.tar.gz](https://github.com/hassanraza-ai/repowalk/actions/runs/52763064187/job/163324622348) | 27976418 | `833e6c6ec383955aab47c6f52107f4b356288346cbc9613cb053296fdef9083f` |
| [RepoWalk-windows-x86_64.zip](https://github.com/hassanraza-ai/repowalk/actions/runs/52763064187/job/163312265788) | 13059777 | `54bed0438fb7534d7786d394920ca9c4ed57b9d3dc986df5fb65186d08e02462` |

The [universal Mac job](https://github.com/hassanraza-ai/repowalk/actions/runs/52763064187/job/163323876436) also checked both architectures and the extracted app and CLI. The draft predates subsequent roadmap work.

## Independent download check

On 2026-12-30 the cloud checkout downloaded the three archives and their three checksum files from draft 503994944 through the authenticated GitHub release assets API. All six byte lengths and SHA-256 digests matched the asset records. Running `sha256sum --check ./*.sha256` in the download directory returned OK for each archive.

Both compressed tar files passed `gzip -t`. Python's `tarfile` listed 15 Linux and 22 macOS entries, including directories. The Windows ZIP contained 14 entries and `ZipFile.testzip()` found no CRC errors. Each archive included the desktop app, CLI, sample files, licenses and starting instructions. No packaged executable was launched. Interactive tests and publication remain open.

Before publication, review the current dependency audit, verify downloaded archives against their checksum files and smoke-test each platform. Recheck the source and hashes if any archive is replaced.

## Rebuild required before distribution

The tagged archives predate the [roadmap lockfile update](https://github.com/hassanraza-ai/repowalk/commit/489b9fdcc0bed3e355d924c3e51adf0d0d7d50b1) for [zbus](https://github.com/RustSec/advisory-db/blob/main/crates/zbus/RUSTSEC-2026-0740.md) and [zvariant](https://github.com/RustSec/advisory-db/blob/main/crates/zvariant/RUSTSEC-2026-0741.md). [Rust Audit](https://github.com/hassanraza-ai/repowalk/actions/runs/52774599440) passed on the updated source with the existing policy. Rebuild from a reviewed, patched revision and repeat verification before distributing binaries. These new checks do not apply retroactively to the archived build.

## Subsequent workflow check

The platform and universal macOS workflows now request [download-artifact v7](https://github.com/actions/download-artifact/blob/37930b1c2abaa49bbe596cd826c3c89aef350131/action.yml), which declares Node 24 and accepts the same name, pattern and path inputs used here. Three steps changed. Artifact names, directory structure, permissions, draft checks and checksums remain unchanged. Verify this change in the next authorized package build. It does not alter any Preview 5 download.
