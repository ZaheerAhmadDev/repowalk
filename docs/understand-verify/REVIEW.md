# Check an AI-generated change

Open **Review**, choose the baseline and the working tree, staged files or another Git revision. Compare. Expand **Check a change against its prompt** and put one requirement on each line. Select **Build checklist**. Follow each suggested file into the existing before/after view and inspect changed guards. Open the project comparison to see potential callers. Look through every unmatched path. Refresh Compare after further edits.

The checklist compares local words in paths and changed facts. It flags common English negatives such as `never`, `avoid` and `don’t` as possible prohibitions. Inspect additions and removals for conflicts even if no keywords match. The flag applies to the whole line, so split mixed instructions. Quoted words, double negatives and idioms can mislead it. The JSON field `possible_prohibition` is a review hint. The checklist cannot establish compliance. Missing matches need manual investigation. **Copy Markdown** includes the prompt and source excerpts. Review them before sharing. Editing a prompt clears its report. Switching comparisons retains the prompt within the open project and clears the results.

```sh
repowalk review --base main --prompt ../requirements.txt --format markdown
repowalk review --base main --target HEAD --format json
repowalk review --staged
repowalk impact --base main --target HEAD --evidence
```

Redirect output outside the project when comparing the working tree. The file limit is 80, the prompt limit is 32 nonempty lines of 200 characters each and findings are capped at 60 per file. Large or binary files may have no preview. Test paths only establish changes to likely test files. Inspect a separately recorded run for actual hits. Neither command executes the project. The impact graph includes tentative name matches. `--evidence` prints one shortest target-side path for each affected entry point. Counts describe all exact and inferred links between each pair of files. A mixed pair can contain both. A zero-hop entry point changed directly. File-level links alone do not establish a runtime chain.

## Direct package changes

Select a changed `package.json` in Review or look for **Package** findings in the CLI checklist. A plus sign means a newly declared name in this manifest, a minus sign means a removal, and a tilde means a changed specification or scope. Moving a name from development to runtime counts as a change. A question mark means one side could not be parsed. Check the diff for exact versions and sources.

This compares direct entries under `dependencies`, `devDependencies`, `peerDependencies` and `optionalDependencies` across the chosen snapshots. The report displays names and current scopes and omits specification strings, which can contain private URLs. It does not resolve lockfiles, inspect transitive packages, run installers or infer that a declaration is used. Imports are reported separately.

## Compare added lines with recorded test hits

In desktop **Review**, choose **Commit or branch** and compare a baseline against the commit used for your test run. Open **Runtime → Line coverage**, enter the full target commit ID and paste LCOV with repository-relative `SF` paths. Add `TN` records to identify tests. After loading, select a changed file and expand **Recorded coverage of added lines**.

The summary covers all additions in the file, including replacements, even if the patch view shows one hunk. A line with a positive count from any test counts once as hit. A line measured only at zero is separate from a line with no measurements. Unmeasured lines can include comments, non-executable lines and paths or lines absent from the local index. The detail shows up to 100 measurements.

The revision is supplied by the person importing the report. RepoWalk requires an exact match to the resolved target Git commit and uses the target file path. It does not apply hits to the working tree, staging area or another commit. Hits do not prove a requirement was met or a branch was exercised. No tests run during import. The CLI checklist export remains independent of the desktop import.
