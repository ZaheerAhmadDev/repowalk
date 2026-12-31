"""Optional live provider checks. Only execute generated fixture code."""
import asyncio
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

CLI = Path(sys.argv[1]).resolve(strict=True)
SERVER = Path(__file__).resolve().parent / "mcp" / "server.py"


async def check_client(root):
    params = StdioServerParameters(
        command=sys.executable, args=["-I", "-B", str(SERVER), str(root)]
    )
    async with stdio_client(params) as streams:
        async with ClientSession(*streams) as client:
            await client.initialize()
            tools = await client.list_tools()
            assert len(tools.tools) == 10
            found = await client.call_tool("find_definition", {"name": "fee"})
            assert json.loads(found.content[0].text)["matches"][0]["id"] == "fees.py:1"


def check(root):
    def run(*args):
        return subprocess.check_output(args, cwd=root, text=True, timeout=60).strip()

    def git(*args):
        return run("git", "-c", "user.name=Fixture", "-c", "user.email=test@example.org",
                   "-c", "commit.gpgsign=false", *args)

    git("init", "-q")
    for body in ["    return x", "    if x < 0:\n        return 0\n    return x * 2"]:
        (root / "fees.py").write_text(f"def fee(x):\n{body}\n", encoding="utf-8")
        git("add", "fees.py")
        git("commit", "-qm", "example")

    head = git("rev-parse", "HEAD")
    (root / "pr.json").write_text(json.dumps({
        "base": {"sha": git("rev-parse", "HEAD~1")}, "head": {"sha": head}
    }), encoding="utf-8")
    (root / "check.py").write_text("from fees import fee\nassert fee(1) == 2\n")
    run(sys.executable, "-m", "coverage", "run", "--branch", "check.py")
    run(sys.executable, "-m", "coverage", "lcov", "-o", "ci.info")
    args = [CLI, "review-pr", "pr.json", root, "--lcov", "ci.info", "--coverage-revision", head]
    file, = json.loads(run(*args))["review"]["files"]
    counts = file["added_coverage"]
    assert (counts["hit"], counts["zero_lines"], counts["unmeasured"]) == (2, [3], 0), counts
    assert counts["branches"] == {"taken": 1, "zero": 1, "block_unreached": 0}
    assert counts["missing_branch_lines"] == [2]
    markdown = run(*args, "--format", "markdown")
    assert "Zero hits on target lines 3." in markdown
    assert "1 taken · 1 zero · 0 block unreached" in markdown
    run(CLI, "learn", root)
    asyncio.run(asyncio.wait_for(check_client(root), timeout=30))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="provider test ") as tmp:
        check(Path(tmp).resolve())
