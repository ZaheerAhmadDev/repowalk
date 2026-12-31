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
    card = subprocess.check_output([CLI, "explain", "shop.py:2"], cwd=folder,
                                   text=True, timeout=60)
    assert "subtotal" in card and "shop.py:1" in card
    execute(CLI, "learn", folder)
    cache = folder / ".repowalk" / "index.json"
    before = cache.read_bytes()
    trace = folder / "slice.json"
    trace.write_text(execute(CLI, "trace-value", "price", "--at", "shop.py:2",
                             "--json", folder).stdout, encoding="utf-8")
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
    for name, arguments in (("find_feature", {"query": "CHECK"}),
                            ("get_change_impact", {"id": "shop.py:1"}),
                            ("trace_value", {"name": "price"})):
        requests.append({"id": len(requests), "method": "tools/call",
                         "params": {"name": name, "arguments": arguments}})
    wire = "".join(json.dumps(dict(r, jsonrpc="2.0")) + "\n" for r in requests)
    server = HERE / "mcp" / "server.py"
    result = execute(sys.executable, "-I", "-B", server, folder, "--trace", trace, data=wire)
    launched = execute(CLI, "serve", "--mcp", folder, "--trace", trace,
                       "--python", sys.executable, data=wire)
    assert launched.stdout == result.stdout
    assert execute(CLI, "serve", folder, data=wire, check=False).returncode != 0
    absent = folder / "absent"
    absent.mkdir()
    failed = execute(CLI, "serve", "--mcp", absent, "--python", sys.executable,
                     data=wire, check=False)
    assert failed.returncode != 0 and not failed.stdout and not list(absent.iterdir())
    replies = list(map(json.loads, result.stdout.splitlines()))
    assert [item["id"] for item in replies] == list(range(1, 9))
    assert replies[0]["result"]["protocolVersion"] == "2025-06-18"
    assert any(t["name"] == "get_callers" for t in replies[1]["result"]["tools"])
    definition = json.loads(replies[2]["result"]["content"][0]["text"])
    assert definition["matches"][0]["id"] == "shop.py:1", definition
    callers = json.loads(replies[3]["result"]["content"][0]["text"])
    assert callers["matches"][0]["symbol"]["name"] == "checkout", callers
    assert replies[4]["error"]["code"] == -32602
    feature, impact, trace_result = [json.loads(r["result"]["content"][0]["text"])
                                     for r in replies[5:]]
    assert feature["matches"][0]["name"] == "checkout"
    assert impact["matches"][0]["distance"] == 1
    assert 2 in trace_result["matches"][0]["lines"]
    assert cache.read_bytes() == before


def impact(folder):
    def git(*args):
        return execute("git", "-C", folder, "-c", "user.name=Fixture", "-c",
                       "user.email=test@example.org", "-c", "commit.gpgsign=false",
                       *args).stdout.strip()

    git("init", "-q")
    (folder / "test_fees.py").write_text("from fees import fee\ndef main():\n    return fee(2)\n")
    for n in (1, 2):
        (folder / "fees.py").write_text(f"def fee(x):\n    return x * {n}\n")
        git("add", "fees.py", "test_fees.py")
        git("commit", "-qm", str(n))
    # Exercise the committed revision export across the CLI/stdio boundary.
    execute(CLI, "learn", folder)
    comparison = folder / "comparison.json"
    comparison.write_text(execute(CLI, "review", folder, "--base", "HEAD~1",
                                  "--target", "HEAD", "--format", "json").stdout,
                          encoding="utf-8")
    wire = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                       "params": {"name": "compare_revisions", "arguments": {}}}) + "\n"
    result = execute(CLI, "serve", "--mcp", folder, "--review", comparison,
                     "--python", sys.executable, data=wire)
    summary = json.loads(json.loads(result.stdout)["result"]["content"][0]["text"])
    assert summary["base"] == git("rev-parse", "HEAD~1")
    assert summary["target"] == git("rev-parse", "HEAD")
    change, = summary["matches"]
    assert change["path"] == "fees.py" and change["status"] == "M"
    assert "return x" not in result.stdout
    event = folder / "local.json"
    event.write_text(json.dumps({"base": {"sha": git("rev-parse", "HEAD~1")},
                                 "head": {"sha": git("rev-parse", "HEAD")}}))
    args = [CLI, "review-pr", event, folder, "--impact"]
    data = json.loads(execute(*args).stdout)["impact"]
    assert data["affected"] == 1
    link, = data["paths"][0]["witness"]
    assert link == dict(exact=0, inferred=1, **{"from": "test_fees.py", "to": "fees.py"})
    assert "0 exact, 1 inferred" in execute(*args, "--format", "markdown").stdout

    coverage = folder / "out-of-scope.info"
    coverage.write_text("SF:fees.py\nDA:2,1\nend_of_record\n"
                        "SF:outside.py\nBRDA:4,0,0,1\nend_of_record\n", encoding="utf-8")
    scoped = [CLI, "review-pr", event, folder, "--lcov", coverage,
              "--coverage-revision", git("rev-parse", "HEAD")]
    assert json.loads(execute(*scoped).stdout)["coverage"]["unmatched_path_records"] == 1
    assert "1 record outside the reviewed paths." in execute(*scoped, "--format", "markdown").stdout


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
    impact(project)
    if (ROOT / ".git").exists():
        review(project)
