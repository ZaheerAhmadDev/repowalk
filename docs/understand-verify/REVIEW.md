# Check an AI-generated change

Open **Review**, choose the baseline and the working tree, staged files or another Git revision. Compare. Expand **Check a change against its prompt** and put one requirement on each line. Select **Build checklist**. Follow each suggested file into the existing before/after view and inspect changed guards. Open the project comparison to see potential callers. Look through every unmatched path. Refresh Compare after further edits.

The checklist compares local words in paths and changed facts. It cannot interpret negation or prove that code satisfies a request. Missing matches need manual investigation. **Copy Markdown** includes the prompt and source excerpts. Review them before sharing. Editing a prompt clears its report. Switching comparisons retains the prompt within the open project and clears the results.

```sh
repowalk review --base main --prompt ../requirements.txt --format markdown
repowalk review --base main --target HEAD --format json
repowalk review --staged
repowalk impact --base main --target HEAD
```

Redirect output outside the project when comparing the working tree. The file limit is 80, the prompt limit is 32 nonempty lines of 200 characters each and findings are capped at 60 per file. Large or binary files may have no preview. Test paths only establish changes to likely test files. Inspect a separately recorded run for actual hits. Neither command executes the project. The impact graph includes tentative name matches.

## Direct package changes

Select a changed `package.json` in Review or look for **Package** findings in the CLI checklist. A plus sign means a newly declared name in this manifest, a minus sign means a removal, and a tilde means a changed specification or scope. Moving a name from development to runtime counts as a change. A question mark means one side could not be parsed. Check the diff for exact versions and sources.

This compares direct entries under `dependencies`, `devDependencies`, `peerDependencies` and `optionalDependencies` across the chosen snapshots. The report displays names and current scopes and omits specification strings, which can contain private URLs. It does not resolve lockfiles, inspect transitive packages, run installers or infer that a declaration is used. Imports are reported separately.
