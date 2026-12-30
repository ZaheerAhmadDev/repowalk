# Verify the downloadable bytes

The old desktop preview used a different version from its CLI, and the container workflow only lived on a publishing branch. Pin the image build to the Linux archive digest and release revision, and run the extracted CLI to check its version. Compare the public image layer with the Linux binary.

GitHub CLI can default to the upstream repository in a fork. Explicitly select the fork. Use the release REST response for asset digests when the CLI omits them. The Mac build can reuse a successful architecture artifact after checking its run, tag and digest.
