"""Prepare two disposable moderator fixtures. No participant data is collected."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

# Only run code generated below, in newly allocated directories. Record real
# calls on both sides of the boundary without adding instrumentation to Git.
RECORDER = """
import json, sys
from pathlib import Path
sys.path.insert(0, str(Path.cwd()))
import main
calls = []
def record(frame, event, arg):
    if event != 'call':
        return
    source, target = frame.f_back, frame.f_code
    if source is None or source.f_code.co_filename == '<string>':
        return
    calls.append(dict(file=Path(source.f_code.co_filename).name, line=source.f_lineno,
                      target=f'{Path(target.co_filename).name}:{target.co_firstlineno}'))
sys.setprofile(record)
answer = main.run(int(sys.argv[1]))
sys.setprofile(None)
print(json.dumps([answer, calls]))
"""


def prepare(parent, cli, name, handler, limit, accepted, rejected):
    root = parent / name
    root.mkdir()
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
               GIT_AUTHOR_DATE="2020-01-01T00:00:00Z", GIT_COMMITTER_DATE="2020-01-01T00:00:00Z")

    def run(*args):
        return subprocess.check_output(args, cwd=root, env=env, text=True, timeout=45).strip()

    def git(*args):
        return run("git", "-c", "user.name=RepoWalk Fixture", "-c",
                   "user.email=fixture@example.org", "-c", "core.autocrlf=false", *args)

    def observe(n):
        return json.loads(run(sys.executable, "-I", "-B", "-S", "-c", RECORDER, str(n)))

    git("init", "-q", "-b", "main")
    (root / "main.py").write_text(
        f'from policy import {handler}\n\ndef run(amount):\n    return {handler}(amount)\n'
        f'\nif __name__ == "__main__":\n    print(run({limit}))\n', encoding="utf-8", newline="\n")
    outcomes = []
    for condition in (">=", ">"):
        (root / "policy.py").write_text(
            f'def {handler}(value):\n    if value {condition} {limit}:\n'
            f'        return accept()\n    return reject()\n\n'
            f'def accept():\n    return "{accepted}"\n\n'
            f'def reject():\n    return "{rejected}"\n', encoding="utf-8", newline="\n")
        git("add", "main.py", "policy.py")
        git("commit", "-qm", "Initial policy" if not outcomes else "Update eligibility")
        outcomes.append(observe(limit)[0])
    if outcomes != [accepted, rejected]:
        raise ValueError("Boundary change was not observed")
    revision = git("rev-parse", "HEAD")
    run(cli, "learn", root)
    index = json.loads((root / ".repowalk/index.json").read_bytes())
    review = json.loads(run(cli, "review", "--base", "HEAD~1", "--target", "HEAD",
                            "--format", "json"))
    if review["target"] != revision or [f["path"] for f in review["files"]] != ["policy.py"]:
        raise ValueError("Unexpected revision comparison")
    traces = []
    for n, expected in ((limit, rejected), (limit + 1, accepted)):
        answer, calls = observe(n)
        if answer != expected or len(calls) != 2:
            raise ValueError("Unexpected execution")
        for call in calls:
            owners = [s["name"] for s in index["symbols"] if s["file"] == call["file"]
                      and s["start_line"] <= call["line"] <= s["end_line"]]
            matches = [e for e in index["edges"] if e["kind"] == "Call"
                       and e["callee"] == call["target"] and e["line"] == call["line"]
                       and [e["caller"]] == owners and e["confidence"] in ("NameOnly", "Exact")]
            if len(matches) != 1:
                raise ValueError(f"Expected one indexed call for {call}")
        record = dict(run=f"{name} {n}", revision=revision, calls=calls)
        path = parent / f"{name}-{n}.json"
        path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
        traces.append(dict(path=path.name, input=n, result=answer))
    return dict(project=name, base=review["base"], revision=revision, handler=handler,
                argument="main.py:4 amount -> policy.py:1 value", changed="policy.py:2",
                boundary=limit, before=accepted, after=rejected, traces=traces)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, type=Path)
    cli = parser.parse_args().cli.resolve(strict=True)
    folder = Path(tempfile.mkdtemp(prefix="repowalk-study-")).resolve()
    answers = [
        prepare(folder, cli, "shipping", "shipping_fee", 50, "free", "standard"),
        prepare(folder, cli, "rewards", "reward_tier", 80, "gold", "silver"),
    ]
    (folder / "moderator.json").write_text(json.dumps(answers, indent=2) + "\n", encoding="utf-8")
    print(folder)
