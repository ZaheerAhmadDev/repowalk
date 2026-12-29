# RepoWalk CLI for Docker

The [public package](https://github.com/users/hassanraza-ai/packages/container/package/repowalk-cli) contains the Linux x86-64 command line from [RepoWalk 2.1 Preview 4](https://github.com/hassanraza-ai/repowalk/releases/tag/desktop-v2.1.0-preview.4). Choose the desktop archive for the graphical app. The container runs as a non-root user and supports offline analysis.

Use `2.1.0-preview.4` for this release or `latest` for the most recently published CLI. Apple silicon and other ARM machines need Linux AMD64 emulation.

```sh
image=ghcr.io/hassanraza-ai/repowalk-cli:2.1.0-preview.4
docker pull "$image"
docker run --rm --network none "$image" --version
docker run --rm --network none "$image" --help
```

The [publishing run](https://github.com/hassanraza-ai/repowalk/actions/runs/52557843232) tested the packaged CLI on the sample project with networking disabled. To pin the exact image, use `ghcr.io/hassanraza-ai/repowalk-cli@sha256:c6d1a48ef15370c8d579ce8cdfb4224c0c7ea82937e55e04b913f3d1274b4c42`.

From your project directory in a POSIX shell, mount the project read-only. RepoWalk needs an index directory, so this command creates the mount point and keeps the index in memory until the container exits.

```sh
mkdir -p .repowalk
docker run --rm --network none --read-only --user "$(id -u):$(id -g)" \
  --tmpfs /repo/.repowalk:mode=1777 -v "$PWD:/repo:ro" "$image" map .
```

To build from this checkout with no registry credentials, run `bash packaging/cli/build.sh`. It verifies the public archive against the pinned SHA-256, builds `repowalk-cli:local`, then maps the sample project offline. Use the local image name in the command above.
