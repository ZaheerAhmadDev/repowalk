"""Exercise the built CLI with an isolated snapshot and the local Git checkout."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CLI = Path(sys.argv[1]).resolve(strict=True)


def execute(*args, data=None, check=True):
    return subprocess.run(
        args, input=data, check=check, capture_output=True, text=True, timeout=60
    )


def snapshot(folder):
    (folder / "shop.py").write_text(
        "def subtotal(price):\n    return price\n\ndef checkout():\n    return subtotal(5)\n",
        encoding="utf-8",
    )
    execute(CLI, "learn", folder)
    cache = folder / ".repowalk" / "index.json"
    before = cache.read_bytes()
    requests = [
        {"id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "integration-test", "version": "1"}}},
        {"method": "notifications/initialized"},
        {"id": 2, "method": "tools/list"},
        {"id": 3, "method": "tools/call", "params": {
            "name": "find_definition", "arguments": {"name": "subtotal"}}},
        {"id": 4, "method": "tools/call", "params": {
            "name": "get_callers", "arguments": {"id": "shop.py:1"}}},
        {"id": 5, "method": "tools/call", "params": {
            "name": "get_source_evidence", "arguments": {"id": "../other.py:1"}}},
    ]
    wire = "".join(json.dumps(dict(r, jsonrpc="2.0")) + "\n" for r in requests)
    server = HERE / "mcp" / "server.py"
    result = execute(sys.executable, "-I", "-B", server, folder, data=wire)
    replies = list(map(json.loads, result.stdout.splitlines()))
    assert [item["id"] for item in replies] == [1, 2, 3, 4, 5]
    assert replies[0]["result"]["protocolVersion"] == "2025-06-18"
    assert any(t["name"] == "get_callers" for t in replies[1]["result"]["tools"])
    definition = json.loads(replies[2]["result"]["content"][0]["text"])
    assert definition["matches"][0]["id"] == "shop.py:1", definition
    callers = json.loads(replies[3]["result"]["content"][0]["text"])
    assert callers["matches"][0]["symbol"]["name"] == "checkout", callers
    assert replies[4]["error"]["code"] == -32602
    assert cache.read_bytes() == before


def review(folder):
    head = execute("git", "-C", ROOT, "rev-parse", "HEAD").stdout.strip()
    event = folder / "pull.json"
    counts = folder / "counts.json"
    event.write_text(json.dumps({"pull_request": {
        "number": 7, "base": {"sha": head}, "head": {"sha": head}}}), encoding="utf-8")
    coverage = folder / "cov.info"
    coverage.write_text("SF:x.py\nDA:1,0\nend_of_record\n", encoding="utf-8")
    args = [CLI, "review-pr", event, ROOT, "--lcov", coverage]
    missing = execute(*args, check=False)
    assert missing.returncode != 0 and "--coverage-revision" in missing.stderr
    mismatch = execute(*args, "--coverage-revision", "0" * 40, check=False)
    assert mismatch.returncode != 0 and "Coverage revision" in mismatch.stderr
    run = {"revision": head, "passed": 3, "failed": 1, "skipped": 2}
    counts.write_text(json.dumps(run), encoding="utf-8")
    args = [CLI, "review-pr", event, ROOT, "--tests", counts]
    report = json.loads(execute(*args).stdout)
    markdown = execute(*args, "--format", "markdown").stdout
    assert head in markdown and "3 passed · 1 failed · 2 skipped" in markdown
    assert "No LCOV supplied" in markdown
    assert report["reported_tests"] == run
    assert report["review"]["base"] == report["review"]["target"] == head
    assert report["review"]["files"] == []
    counts.write_text(json.dumps(dict(run, revision="0" * 40)), encoding="utf-8")
    stale = execute(*args, check=False)
    assert stale.returncode != 0 and "Test revision" in stale.stderr


with tempfile.TemporaryDirectory(prefix="repowalk smoke ") as tmp:
    project = Path(tmp).resolve()
    snapshot(project)
    if (ROOT / ".git").exists():
        review(project)
