# Check an AI-generated change

Open **Review**, choose the baseline and the working tree, staged files or another Git revision. Compare. Expand **Check a change against its prompt** and put one requirement on each line. Select **Build checklist**. Follow each suggested file into the existing before/after view and inspect changed guards. Open the project comparison to see potential callers. Look through every unmatched path. Refresh Compare after further edits.

The checklist compares local words in paths and changed facts. It flags common English negatives such as `never`, `avoid` and `don’t` as possible prohibitions. Inspect additions and removals for conflicts even if no keywords match. Each flag applies to a clause. For example, `Add shipping, but do not change tax` produces two checks. Simple contrasts, semicolons followed by whitespace and some explicit negative instructions start new clauses. Check the split before relying on it. Up to 32 clauses of 200 characters each are shown. Each file lead gives the first matching finding or identifies a path-only match. JSON `finding_indices` entries correspond to `leads` in order and use null for path-only matches. Quoted words, double negatives and idioms can mislead it. The JSON field `possible_prohibition` is a review hint. The checklist cannot establish compliance. Missing matches need manual investigation. **Copy Markdown** includes the prompt and source excerpts. Review them before sharing. Editing a prompt clears its report. Switching comparisons retains the prompt within the open project and clears the results.

```sh
repowalk review --base main --prompt ../requirements.txt --format markdown
repowalk review --base main --target HEAD --format json
repowalk review --staged
repowalk impact --base main --target HEAD --evidence
```

Redirect output outside the project when comparing the working tree. The file limit is 80, the prompt limit is 32 nonempty lines of 200 characters each and findings are capped at 60 per file. Large or binary files may have no preview. Test paths only establish changes to likely test files. Inspect a separately recorded run for actual hits. Neither command executes the project. The impact graph includes tentative name matches. `--evidence` prints one shortest target-side path for each affected entry point. Counts describe all exact and inferred links between each pair of files. A mixed pair can contain both. A zero-hop entry point changed directly. File-level links alone do not establish a runtime chain.

## Direct package changes

Select a changed `package.json` or `composer.json` in Review or look for **Package** findings in the CLI checklist. A plus sign means a newly declared name in this manifest, a minus sign means a removal, and a tilde means a changed specification or scope. Moving a name from development to runtime counts as a change. A question mark means one side could not be parsed. Check the diff for exact versions and sources.

For Composer, `require` and `require-dev` include platform requirements such as `php` or `ext-json`. Check these separately from installed libraries. A rename between Composer and npm reports removal and addition even for an identical name.

For npm, Review compares direct entries under `dependencies`, `devDependencies`, `peerDependencies` and `optionalDependencies` across the chosen snapshots. The report displays names and current scopes and omits specification strings, which can contain private URLs. It does not resolve lockfiles, inspect transitive packages, run installers or infer that a declaration is used. Imports are reported separately.

## Compare added lines with recorded test hits

In desktop **Review**, choose **Commit or branch** and compare a baseline against the commit used for your test run. Open **Runtime → Line coverage**, enter the full target commit ID and paste LCOV with repository-relative `SF` paths. Add `TN` records to identify tests. After loading, select a changed file and expand **Recorded coverage of added lines**.

The summary covers all additions in the file, including replacements, even if the patch view shows one hunk. A line with a positive count from any test counts once as hit. A line measured only at zero is separate from a line with no measurements. Unmeasured lines can include comments, non-executable lines and paths or lines absent from the local index. The detail shows up to 100 measurements.

The revision is supplied by the person importing the report. RepoWalk requires an exact match to the resolved target Git commit and uses the target file path. It does not apply hits to the working tree, staging area or another commit. Line hits do not prove a requirement was met or a branch was exercised. No tests run during import. The CLI checklist export remains independent of the desktop import.

## Review a pull request offline

Save a GitHub pull request REST object or an event containing `pull_request` outside the checkout. Both `base.sha` and `head.sha` must be full 40-digit hexadecimal commit IDs available in the local repository. The command does not fetch branches, check out files or execute tests.

```sh
repowalk review-pr ../pull.json . > ../review.json
repowalk review-pr ../pull.json . --tests ../tests.json > ../with-tests.json
repowalk review-pr ../pull.json . --format markdown --tests ../tests.json > ../review.md
```

JSON is the default. Use `--format markdown` for a readable checklist with reported totals, coverage limits and links in file order. The `--lcov` and `--coverage-revision` options work with both formats. Markdown output can contain source excerpts. Inspect the report before sharing.

The report compares the two supplied tips directly. Changes made on the base branch since divergence can make this differ from GitHub’s merge-base view. Inspect the resolved IDs, omitted files and unavailable evidence. The metadata does not authenticate the sender or repository.

The optional test file contains `revision` (the exact lowercase head SHA) and unsigned integer totals `passed`, `failed` and `skipped`. Counts for other revisions are rejected, including merge commits. Missing evidence is null. Totals are supplied by the user and do not show which changed lines were covered. Each input file is limited to 2 MiB. Inspect exported source excerpts before sharing.

## Inspect a line’s history

Select a source line in **Code**, then choose **Review → Line history**. RepoWalk checks the selected buffer against the current local HEAD commit and asks Git for up to 100 commits that affected the line. The dates and subjects come from local history. The results describe Git’s line tracking and may be incomplete in shallow clones or across rewrites. **From** and **To** compare whole project revisions.

If the selected file differs from HEAD, inspect its working-tree changes instead. Staged changes, new files and the virtual empty line at the end of a file do not have a matching HEAD location. **History** and **Today** restore the project-wide list.

## Include LCOV in a PR report

```sh
repowalk review-pr ../pull.json . --lcov ../coverage.info --coverage-revision "$TESTED_HEAD" > ../review.json
```

Supply the full lowercase commit ID from the coverage producer in `TESTED_HEAD`. A mismatch with the supplied PR head stops the export. The input is limited to 2 MiB. Paths must match repository-relative target paths among the first 80 changed files. Unmatched path records are counted. An input with no matching measurements is rejected. The revision is an assertion by the importer.

Each available `review.files[].added_coverage` gives hit, zero and unmeasured counts for target-side additions. Up to 100 zero-hit line numbers appear in `zero_lines`. The remaining count is in `omitted_zero_lines`. If the patch cannot be aligned, the field is absent. No test names or LCOV contents are copied to the report.

## Open the original source

The offline PR report includes `source_links` in file order. Each entry provides the project-relative path and GitHub links at the exact base and head revisions. For a rename, the base link uses the previous path. Additions have no base link and deletions have no head link. Missing repository metadata or a missing Git prefix leaves the corresponding link null.

Links use the supplied `base.repo.full_name` and `head.repo.full_name` from the PR metadata. A fork can therefore point to a different owner. RepoWalk validates path syntax but does not authenticate the metadata or contact GitHub. Check the named repositories and private paths before sharing.

## Which files change together?

In Review, open **History** or **Today**, then expand **Frequently changed files**. The top 30 paths rank by commits touching the file, with lines added plus removed breaking ties. Expand a file to see the leading author’s commit count and up to five paths that changed alongside it in at least two commits. Counts use author email without displaying addresses. Multiple addresses can represent one person, and shared commits can bundle unrelated changes.

The summary reads up to 100 non-merge commits from the newest displayed revision in the current project. It counts a rename as removal and addition. Binary changes count toward frequency only. Output over 4 MiB produces an error instead of a partial ranking.

## Import a pull request

Choose **Review → Import PR** and select a local GitHub pull request or pull request event JSON file up to 2 MiB. The desktop and CLI share validation for the two full commit IDs. Both commits must already exist locally. This compares the exact base and head snapshots, which can differ from GitHub’s merge-base diff. The app ignores remote URLs, performs no checkout and does not fetch missing commits. Cancel to retain your existing comparison.

## Include static impact in a PR export

Use `repowalk review-pr event.json --impact --format markdown` or choose JSON. The optional analysis parses the two local revision trees. It reports affected test and entry-point paths, unresolved link counts, and up to 50 witness paths of 12 links each. Each link separates exact and inferred evidence. A zero-hop result identifies a directly changed file. Missing or inferred relationships can hide downstream behavior.

### Reproduce the provider checks

Use a disposable Python environment with coverage 7.18.1 and mcp 2.4.1. These dependencies are only needed for this optional integration test. From the repository root run the following commands.

```sh
cargo build --locked -p repowalk-cli
python -I -B integrations/providers.py target/debug/repowalk
```

The script creates two Git commits in a temporary project and runs only its own generated example under coverage.py with branch collection enabled. It checks that the LCOV import reports two added lines hit and the unvisited return on line 3 in JSON and Markdown. RepoWalk also checks both branch outcomes at line 2. Line hits do not establish full branch coverage. The same test connects an MCP SDK client over stdio, lists ten tools and verifies the fee definition against the index.

### Which outcomes were exercised?

When the report includes LCOV `BRDA`, **Code → Run** shows branch counts on the verified line. **Review** and `review-pr` count branches only on added lines of the matching revision. Branch identities use the source path, line, block and provider branch ID, including coverage.py labels. Repeated tests count a branch once. A positive count wins over a measured zero, and zero wins over `-` (block never reached). Only combine runs from the same instrumentation.

If `branches` is absent, there are no branch measurements for those additions. The JSON fields `missing_branch_lines` and `omitted_branch_lines` identify up to 100 lines with untaken outcomes and count the rest. An unreported outcome cannot be inferred from line hits. Review the actual guard before deciding which tests to add.

### Read declaration and default changes

Review compares the text of matching function headers and names changed parameter defaults separately for simple Python, JavaScript and TypeScript parameters. It also follows variable-bound arrow functions and qualifies method names by their enclosing class or Rust implementation. Header text can change because of formatting or annotations. This is a lead to check callers, not a compatibility verdict.

Duplicate observations are omitted. A parser error or an exhausted function, effect or syntax scan produces a partial-comparison warning. One-sided observations are suppressed when the missing side was incomplete. Inspect the raw patch for constructs that are outside these checks.

## Test priorities

Open **Health → Test priorities**. The distributions count indexed functions and methods outside recognized test paths. Each bar is relative to the tallest in its chart. Complexity counts require a control-flow graph. Same-line ID collisions are excluded. The direct resolution percentage counts call links only.

Select **No direct test links** to find complex functions without an exact incoming call from a recognized test file. Indirect tests, dynamic dispatch and unusual filenames can leave gaps. Clear the filter and use **Open test call** to inspect one exact link. A static link cannot establish execution.

In Git projects, **Load recent file changes** reads up to 100 non-merge commits at the indexed revision in the background. **Files changed twice or more** narrows the list to frequently edited files. Commit counts and line churn describe the file as a whole. Open a function, inspect its guards and use Back to return to the same review.

## Review TOML manifests

Review reads Git snapshots of **Cargo.toml** and **pyproject.toml**. Rust reports distinguish direct, development, build, target-specific and workspace declarations. Renamed crates are grouped by their declared package name. A workspace declaration does not establish that any member uses it. Changes to a declaration, alias, source, target or constraint can produce a modification.

For Python the scanner reads project requirements, optional groups, dependency groups and build-system requirements using the [conservative requirement syntax](PYTHON-REVIEW.md). Dynamic dependencies, extras, direct URLs, included groups and Poetry dependency tables produce an unknown comparison. Other tool-specific settings, transitive resolution and lockfile changes are outside this check.

Package findings contain names and scope labels only. They omit versions, target selectors, private URLs and paths. Inspect the original diff locally before sharing any source.

## Unmatched LCOV records

The PR report counts every valid line (`DA`) and branch (`BRDA`) record outside the reviewed paths in `coverage.unmatched_path_records`. This counts input records before duplicate aggregation. The desktop index also excludes records beyond the indexed file’s length. Excluded records never contribute hits or branch outcomes. Reports with no matching measurements are rejected.
