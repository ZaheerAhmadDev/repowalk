import io
import json
from pathlib import Path
import unittest
from unittest.mock import MagicMock, mock_open, patch

import run


class FieldChecks(unittest.TestCase):
    def setUp(self):
        self.case = {"repo": "org/source", "sha": "a" * 40,
                     "path": "nested/a file.py", "symbol": "total", "line": 2}
        self.hit = {"target": "nested/a file.py:2", "line": 2, "path": self.case["path"]}

    def test_subprocess_failure(self):
        failed = MagicMock(returncode=-6, stderr=b"memory allocation of 123 bytes failed")
        with patch.object(run.subprocess, "run", return_value=failed):
            stats = run.measure(["cli"])
        self.assertEqual(stats["failure"], "signal 6 (allocation failed)")
        self.assertIn("peak_kib", stats)
        self.assertNotIn("output", stats)

    def test_timeout(self):
        with patch.object(run.subprocess, "run",
                          side_effect=run.subprocess.TimeoutExpired("cli", 900)):
            self.assertEqual(run.measure(["cli"])["failure"], "timeout after 900s")

    def test_only_exact_definition_counts(self):
        wrong = dict(self.hit, target="nested/a file.py")
        self.assertEqual(run.rank(self.case, [wrong, self.hit]), 2)
        self.assertIsNone(run.rank(self.case, [wrong, dict(self.hit, line=1)]))
        run.verify_anchor(self.case, "# prelude\ndef total(): pass")
        with self.assertRaises(ValueError):
            run.verify_anchor(self.case, "def total(): pass\n# shifted")

    def test_percentiles_and_memory(self):
        samples = [{"ms": n, "peak_kib": 20 - n} for n in range(1, 21)]
        result = run.summary(samples)
        self.assertEqual(result["median_ms"], 10.5)
        self.assertEqual(result["p95_ms"], 19)
        self.assertEqual(result["peak_kib"], 19)

    def test_paths(self):
        for path in ["/root", "a/../b", ".git/config", ".repowalk/index.json",
                     "sub/.GIT/HEAD", "a\\b", "./a", "a//b"]:
            self.assertFalse(run.safe_path(path))
        self.assertTrue(run.safe_path(self.case["path"]))

    def test_snapshot_uses_only_regular_blobs(self):
        tree = (b"100644 blob abc\tnested/a file.py\0"
                b"120000 blob def\tlink\0"
                b"160000 commit aaa\tsubmodule\0"
                b"100644 blob fff\t../outside\0")
        proc = MagicMock()
        proc.stdout = io.BytesIO(b"abc blob 4\na\nbc\n")
        proc.wait.return_value = 0
        output = mock_open()
        with patch.object(run.subprocess, "check_output", return_value=tree), \
                patch.object(run.tempfile, "TemporaryFile", return_value=io.BytesIO()), \
                patch.object(run.subprocess, "Popen") as child, \
                patch.object(Path, "open", output), patch.object(Path, "mkdir"):
            child.return_value.__enter__.return_value = proc
            stats = run.snapshot(Path("clone"), self.case["sha"], Path("copy"))
        output().write.assert_called_once_with(b"a\nbc")
        self.assertEqual(stats, {"bytes": 4, "regular_files": 1, "skipped_entries": 3})

    def test_warm_failure_keeps_cold_metrics(self):
        learn = {"ms": 1, "peak_kib": 25, "output": "Learned 1 files · 1 symbols"}
        with patch.object(run, "snapshot", return_value={}), \
                patch.object(run.tempfile, "TemporaryDirectory") as tmp, \
                patch.object(Path, "read_text", return_value="# comment\ndef total(): pass"), \
                patch.object(run, "sample", side_effect=[learn, learn, ValueError("signal 6")]):
            tmp.return_value.__enter__.return_value = "/mock"
            row = run.benchmark(self.case, "clone", "repowalk", 2)
        self.assertEqual(row["status"], "error")
        self.assertEqual(row["completed_warm_runs"], 1)
        self.assertEqual(row["cold_learn"]["peak_kib"], 25)
        self.assertIn("warm learn", row["reason"])

    def test_inconsistent_search_is_a_miss(self):
        learn = {"ms": 1, "peak_kib": 25, "output": "Learned 1 files · 1 symbols"}
        found = dict(learn, output=json.dumps([self.hit]))
        missed = dict(learn, output="[]")
        with patch.object(run, "snapshot", return_value={}), \
                patch.object(run.tempfile, "TemporaryDirectory") as tmp, \
                patch.object(Path, "read_text", return_value="# comment\ndef total(): pass"), \
                patch.object(run, "sample", side_effect=[learn] * 3 + [found, missed, found]):
            tmp.return_value.__enter__.return_value = "/mock"
            row = run.benchmark(self.case, "clone", "repowalk", 2)
        self.assertEqual(row["status"], "miss")
        self.assertEqual(row["expanded_rank"], 1)
        self.assertEqual(row["warm_find"]["samples"], 2)
        self.assertEqual(row["top20_ranks"], [1, None])


if __name__ == "__main__":
    unittest.main()
