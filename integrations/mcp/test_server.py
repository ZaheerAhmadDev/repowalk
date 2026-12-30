import contextlib
import io
import json
import unittest
from unittest.mock import patch
from pathlib import Path

import server


def symbol(file, name):
    return dict(file=file, id=file + ":1", name=name, start_line=1, end_line=2, doc="private")


class Snapshot(unittest.TestCase):
    def setUp(self):
        self.idx = dict(indexed_at="fixture", files=[], symbols=[
            symbol("tests/a.py", "test_f"), symbol("b.py", "f"), symbol("../outside", "f")
        ], edges=[dict(kind="Call", caller="tests/a.py:1", callee="b.py:1",
                       line=2, confidence="NameOnly")])

    def test_edges(self):
        for name in ("find_related_tests", "get_callers"):
            row, = server.query(self.idx, name, {"id": "b.py:1"})["matches"]
            self.assertEqual(row["confidence"], "NameOnly")
            self.assertEqual(row["symbol"]["name"], "test_f")
        out = server.query(self.idx, "get_execution_path", {"id": "tests/a.py:1"})
        self.assertEqual(out["matches"][0]["symbol"]["name"], "f")

    def test_enclosing_name_needs_one_local_definition(self):
        self.idx["edges"][0]["caller"] = "test_f"
        self.idx["call_sites"] = [dict(file="tests/a.py", line=2, enclosing="test_f")]
        self.idx["symbols"].append(symbol("other.py", "test_f"))
        def query():
            return server.query(self.idx, "get_callers", {"id": "b.py:1"})["matches"]
        self.assertEqual(query()[0]["symbol"]["file"], "tests/a.py")
        self.idx["call_sites"][0]["line"] = 4
        self.assertEqual(query(), [])
        self.idx["call_sites"][0]["line"] = 2
        self.idx["symbols"].append(dict(symbol("tests/a.py", "test_f"),
                                        start_line=2, id="tests/a.py:2"))
        self.assertEqual(query(), [])

    def test_bounds(self):
        matches = server.query(self.idx, "find_definition", {"name": "f"})["matches"]
        self.assertEqual(len(matches), 1)
        self.assertNotIn("doc", matches[0])
        self.idx["symbols"] *= 30
        result = server.query(self.idx, "find_definition", {"name": "f"})
        self.assertTrue(result["truncated"])
        self.assertEqual(len(result["matches"]), 25)
        with self.assertRaises(ValueError):
            server.query(self.idx, "get_callers", {"id": "b.py:1"})

    def test_paths(self):
        for path in ("../outside", "/tmp/file", "C:\\etc", "..\\bad"):
            with self.assertRaises(ValueError):
                server.query(self.idx, "get_source_evidence", {"id": path})
        with patch.object(Path, "resolve", side_effect=[Path("/root"), Path("/other")]):
            with self.assertRaises(ValueError):
                server.load(Path("/root"))

    def test_wire(self):
        data = b"x" * 66000 + b"\n"
        for method in ("initialize", "tools/list", "tools/call", "unknown"):
            req = dict(jsonrpc="2.0", id=4, method=method,
                       params={"name": "get_repository_overview"})
            data += json.dumps(req).encode() + b"\n"
        data += b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n'
        with contextlib.redirect_stdout(io.StringIO()) as output:
            server.serve(self.idx, io.BytesIO(data))
        bad, init, tools, result, unknown = map(json.loads, output.getvalue().splitlines())
        self.assertIn("error", bad)
        self.assertEqual(init["result"]["protocolVersion"], server.PROTOCOL)
        self.assertEqual(len(tools["result"]["tools"]), 6)
        self.assertNotIn("private", str(result))
        self.assertIn("content", result["result"])
        self.assertEqual(unknown["error"]["code"], -32601)


if __name__ == "__main__":
    unittest.main()
