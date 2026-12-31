# Review Python requirements

In Review, compare a change to a file named `requirements.txt` anywhere in the project. The CLI command `repowalk review --staged` reads the staged snapshot. Neither comparison invokes pip or follows includes.

For example, a staged addition of `Flask==3.1.2` produces **+ Package flask (pip)**. A later unstaged addition of `fastapi` appears only when comparing the working tree. A changed constraint gets a tilde and a removal gets a minus sign. Package findings omit version strings. Source diffs can still contain sensitive text.

The comparison accepts bare distribution names and comma-separated numeric constraints using `==`, `!=`, `>=`, `<=`, `>`, `<` or `~=` with at least two components for compatible releases. Case, runs of dots, underscores and hyphens in names, spacing around constraints and comments are normalized. Reordering constraints can still produce a change.

An unsupported line or duplicate normalized name makes the entire manifest comparison unknown. Examples include environment markers, extras, URLs, hashes, prereleases, continuations and nested requirements. Check the original diff when a question mark appears. This check cannot determine which versions are installed or what indirect dependencies they require.
