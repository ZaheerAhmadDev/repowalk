"""Companion to the RepoWalk field guide. Run from the Flask 3.1.2 root."""
import json
from pathlib import Path
import secrets
import subprocess
import sys

import flask
import pytest


def record_test():
    calls = []

    def observe(frame, event, arg):
        if event != "call" or frame.f_code != flask.get_flashed_messages.__code__:
            return
        caller = frame.f_back
        relative = Path(caller.f_code.co_filename).resolve().relative_to(Path.cwd())
        calls.append({
            "file": relative.as_posix(),
            "line": caller.f_lineno,
            "target": f"src/flask/helpers.py:{frame.f_code.co_firstlineno}",
        })

    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    previous = sys.getprofile()
    sys.setprofile(observe)
    try:
        result = pytest.main(["-q", "tests/test_basic.py::test_flashes"])
    finally:
        sys.setprofile(previous)
    if result or not calls:
        raise SystemExit("Expected a passing test and at least one recorded call.")
    print(json.dumps(dict(run="flask", revision=revision, test="test_flashes", calls=calls)))


def read_twice(filtered):
    app = flask.Flask(__name__)
    app.secret_key = secrets.token_bytes(32)
    with app.test_request_context():
        flask.flash("Saved", "info")
        first = flask.get_flashed_messages(category_filter=["error"] if filtered else [])
        print("in session:", "_flashes" in flask.session)
        second = flask.get_flashed_messages(with_categories=True)
        print(first, second)
        assert first == ([] if filtered else ["Saved"])
        assert second == [("info", "Saved")]


if __name__ == "__main__":
    if Path(flask.__file__).resolve() != Path("src/flask/__init__.py").resolve():
        raise SystemExit("From the Flask root, set PYTHONPATH=src before running.")
    if sys.argv[1:] == ["trace"]:
        record_test()
    elif sys.argv[1:] in ([], ["filtered"]):
        read_twice(bool(sys.argv[1:]))
    else:
        raise SystemExit("Usage: python flask_lab.py [trace|filtered]")
