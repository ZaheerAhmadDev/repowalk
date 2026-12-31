import io
import unittest
from pathlib import Path

import score

HEADER = Path(__file__).with_name("observations.csv").read_text()
ROW = "P01,ai,candidate," + "1" * 40 + ",unaided,179,assisted,missed,unaided,unaided,2,3,navigation\n"


def run(*rows):
    return score.report(score.read(io.StringIO(HEADER + "".join(rows))))


class Study(unittest.TestCase):
    def test_blank_is_not_zero_success(self):
        self.assertIn("No observations", run())

    def test_assistance_missing_times_and_return_denominators(self):
        data = run(ROW, ROW.replace("P01", "P02").replace("unaided,179", "missed,"),
                   ROW.replace("P01", "P03").replace("179", "180").replace(",2,3,", ",0,0,"))
        self.assertIn("feature unaided 0/3 (0.0%), assisted 3", data)
        self.assertIn("under 180s 1/3", data)
        self.assertIn("correct returns 4/6", data)
        self.assertIn("navigation 3", data)
        self.assertNotIn("P01", data)

    def test_separate_builds_and_no_navigation(self):
        baseline = ROW.replace("candidate", "baseline").replace("1" * 40, "2" * 40).replace(",2,3,", ",0,0,")
        data = run(ROW, baseline)
        self.assertIn("correct returns unmeasured", data)
        self.assertEqual(data.count("all  1 of 15"), 2)

    def test_reject_malformed_or_inconsistent_records(self):
        for extra in (ROW, ROW.replace(",ai,", ",developer,").replace("candidate", "baseline"),
                      ROW.replace("P01", "P02").replace("1" * 40, "2" * 40),
                      ROW.replace("P01", "Ada"), ROW.replace("P01", "P02").replace("179", ""),
                      ROW.replace("P01", "P02").replace(",2,3,", ",4,3,")):
            with self.assertRaises(ValueError):
                run(ROW, extra)
