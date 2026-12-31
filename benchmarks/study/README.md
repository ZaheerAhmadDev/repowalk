# Prepare the two practice projects

For a moderator dry run use Git, Python 3.10+ and a CLI built from this branch.
From the RepoWalk checkout run the following.

```sh
cargo build --locked -p repowalk-cli
python3 -I -B benchmarks/study/prepare.py --cli target/debug/repowalk
```

The command prints a fresh temporary directory. Open **shipping** or **rewards**
as the project. Keep the parent directory private. It contains the moderator
answer key and four traces. The script only executes its own small Python
fixtures, creates two local commits per project and uses RepoWalk to check the
revision comparison and unique indexed calls. It never pushes a repository or
collects participant data.

1. Start at the entry point. Follow the value through the named policy.
2. Compare HEAD~1 with HEAD in Review. Identify a distinguishing input.
3. Import one matching JSON trace through Runtime, then compare with the other
   run. Separate the observed calls from other branches visible in the code.
4. Return to the original expression. Verify the same location is selected.

Both projects use the same boundary change. They help moderators rehearse
the procedure. For actual timing comparisons select unfamiliar, independently
validated tasks to control for learning. Follow the [study protocol](../../docs/understand-verify/study/README.md).
