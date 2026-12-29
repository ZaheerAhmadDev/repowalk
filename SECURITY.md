# Security Policy

## Security properties

repowalk is designed to be safe to point at any checkout:

- **Local analysis.** Indexing, navigation, editing and export run without a model or network. There is no telemetry.
- **Optional model requests.** Choosing Send in Ask AI starts a separate Python helper with the reviewed context and question. Use a trusted Python installation and endpoint. Local mode uses loopback HTTP. A local server may itself forward data. Hosted mode uses the explicitly configured HTTPS URL and bearer key. The helper does not follow redirects. Model answers are displayed as untrusted text. Requests and answers are excluded from saved sessions. Treat repository comments and model responses as potentially misleading.
- **It reads the repository you open** and writes only inside
  `<repo>/.repowalk/` plus the `repowalk-*` files you explicitly export from the
  export menu or the CLI.
- **No repository code execution.** Files are parsed with tree-sitter, never run, and no
  build system is invoked.
- Text mode can save edits to a file you opened (`Ctrl+S`) — the single write
  path into your source tree, and it is manual and explicit.

## Supported versions
repowalk is in early development. Only the latest release is supported.

## Reporting a vulnerability
If you discover a security issue, please report it by opening a GitHub security advisory or by contacting the maintainers privately. Do not disclose it publicly until we've had a chance to address it.
