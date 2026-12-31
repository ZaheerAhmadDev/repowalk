#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
tag=desktop-v2.1.0-preview.6
revision=5779d340a2fca68bf560ee101425a1dde72f5ab5
checksum=06418b7e91493caf6710ba4d0ca686500887323d5f85bd9ae1827c3efadf4610
name=RepoWalk-linux-x86_64
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
archive=${1:-"$tmp/$name.tar.gz"}
if [[ $# -eq 0 && -n ${GITHUB_ACTIONS:-} ]]; then
  # During release staging the public URL does not exist yet. Read only the
  # matching tag build. The same pinned SHA-256 applies to either source.
  run=$(gh run list --workflow desktop-packages.yml --commit "$revision" --event push \
    --json databaseId,headBranch --jq ".[] | select(.headBranch == \"$tag\") | .databaseId" | head -1)
  if [[ -n "$run" ]]; then
    gh run download "$run" --name desktop-ubuntu-22.04 --dir "$tmp" || rm -f "$archive"
  fi
fi
if [[ $# -eq 0 && ! -f "$archive" ]]; then
  curl -fsSL --retry 3 "https://github.com/hassanraza-ai/repowalk/releases/download/$tag/$name.tar.gz" -o "$archive"
fi
printf '%s  %s\n' "$checksum" "$archive" | sha256sum -c -
tar -xzf "$archive" -C "$tmp" "$name/repowalk" "$name/LICENSE"
chmod 755 "$tmp/$name/repowalk"
docker build --platform linux/amd64 -f packaging/cli/Dockerfile \
  --label "org.opencontainers.image.revision=$revision" \
  --label "org.opencontainers.image.version=${tag#desktop-v}" \
  --tag repowalk-cli:local "$tmp/$name"
docker run --rm --network none repowalk-cli:local --version | grep -Fx "repowalk ${tag#desktop-v}"
# Keep the project read-only. RepoWalk writes its index into this temporary cache.
mkdir -p "$tmp/sample/.repowalk"
cp fixtures/sample/*.rs fixtures/sample/*.py "$tmp/sample/"
chmod -R a+rX "$tmp/sample"
docker run --rm --network none --read-only \
  --tmpfs /repo/.repowalk:mode=1777 -v "$tmp/sample:/repo:ro" \
  repowalk-cli:local map . | tee "$tmp/map.txt"
grep -F 'Entrypoints (2): main.rs, tool.py' "$tmp/map.txt"
