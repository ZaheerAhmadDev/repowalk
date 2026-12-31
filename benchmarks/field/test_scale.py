"""Regression checks for generated scale landmarks and strict reference scoring."""
import ast
import unittest

import scale


class ScaleTests(unittest.TestCase):
    def test_landmarks(self):
        for index in (0, 49, 4999):
            code = scale.module(index)
            self.assertEqual(code.count("\n"), 1000)
            tree = ast.parse(code)
            self.assertEqual(len(tree.body), 100)
            for slot in range(50):
                function, caller = tree.body[2 * slot:2 * slot + 2]
                self.assertEqual(function.lineno, slot * 20 + 1)
                call = caller.body[1].body[0].value
                self.assertEqual(call.lineno, function.lineno + 11)
                self.assertEqual(call.func.id, function.name)
                self.assertEqual(function.name, f"normalize_{index:04}_{slot:02}")

    def test_resolution(self):
        site = {"file": "a", "line": 12}
        for resolved, guesses, expected in [
            ([], [], "missing"),
            ([site], [], "resolved"),
            ([], [site], "name_only"),
            ([site, dict(site, line=15)], [], "incorrect"),
            ([dict(site, file="b")], [site], "incorrect"),
        ]:
            data = {"resolved": resolved, "by_name": guesses}
            self.assertEqual(scale.resolution(data, "a", 12), expected)


if __name__ == "__main__":
    unittest.main()
