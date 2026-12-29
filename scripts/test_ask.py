"""Run with python3 -B scripts/test_ask.py. No external network or model."""
import http.server
import json
import os
import subprocess
import sys
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

import ask


class Stub(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        self.server.payload = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.server.auth = self.headers.get("Authorization")
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b'{"choices":[{"message":{"content":"Read main.rs:5"}}]}')

    def log_message(self, *args):
        pass


class Bridge(unittest.TestCase):
    def test_loopback(self):
        with http.server.HTTPServer(("127.0.0.1", 0), Stub) as server:
            worker = threading.Thread(target=server.serve_forever, daemon=True)
            worker.start()
            try:
                result = subprocess.run(
                    [sys.executable, "-I", "-X", "utf8", "-c", Path(ask.__file__).read_text(),
                     "local", f"http://127.0.0.1:{server.server_port}/v1/chat/completions", "small"],
                    input="What calls café?", text=True, capture_output=True, check=True, timeout=10,
                    env={**os.environ, "REPOWALK_API_KEY": "unused"})
                self.assertEqual(result.stdout.strip(), "Read main.rs:5")
                self.assertIsNone(server.auth)
                self.assertEqual(server.payload["messages"][1]["content"], "What calls café?")
            finally:
                server.shutdown()
                worker.join()

    @patch.dict(os.environ, REPOWALK_API_URL="https://example.invalid/chat", REPOWALK_API_KEY="test")
    @patch("ask.http.client.HTTPSConnection")
    def test_hosted_and_no_redirect(self, https):
        conn = https.return_value
        response = conn.getresponse.return_value
        response.status = 200
        response.read.return_value = b'{"choices":[{"message":{"content":"answer"}}]}'
        url = os.environ["REPOWALK_API_URL"]
        self.assertEqual(ask.ask("api", url, "large", "why"), "answer")
        self.assertEqual(conn.request.call_args.args[3]["Authorization"], "Bearer test")
        response.status = 302
        with self.assertRaises(ValueError):
            ask.ask("api", url, "large", "why")
        self.assertEqual(conn.request.call_count, 2)

    def test_rejects_unapproved_destinations_and_large_input(self):
        for mode, url in [("api", "http://example.invalid"), ("local", "http://example.invalid"),
                          ("local", "http://127.0.0.1@remote.invalid"), ("api", "https://other.invalid")]:
            with self.assertRaises(ValueError):
                ask.ask(mode, url, "model", "hello")
        with self.assertRaises(ValueError):
            ask.ask("local", "http://127.0.0.1", "model", "a" * 6001)


if __name__ == "__main__":
    unittest.main()
