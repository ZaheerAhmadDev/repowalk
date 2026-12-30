# The build context contains only the verified Linux release CLI and its license.
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
LABEL org.opencontainers.image.source="https://github.com/hassanraza-ai/repowalk" \
      org.opencontainers.image.title="RepoWalk CLI" \
      org.opencontainers.image.description="Offline repository maps, symbol search, call flows and architecture reports" \
      org.opencontainers.image.licenses="Apache-2.0"
COPY LICENSE /usr/share/doc/repowalk/LICENSE
COPY repowalk /usr/local/bin/repowalk
WORKDIR /repo
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/repowalk"]
CMD ["--help"]
