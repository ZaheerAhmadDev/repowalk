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

    def test_unpaired_and_identical_builds(self):
        baseline = ROW.replace("candidate", "baseline")
        self.assertIn("No matched participants", run(ROW, baseline.replace("P01", "P02")))
        self.assertIn("Same revision", run(ROW, baseline))
        self.assertNotIn("candidate minus baseline", run(ROW, baseline))

    def test_pairs_exclude_unmatched_and_assisted_times(self):
        baseline = ROW.replace("candidate", "baseline").replace("1" * 40, "2" * 40)
        data = run(ROW, baseline.replace("179", "200"),
                   ROW.replace("P01", "P02").replace("unaided,179", "assisted,15"),
                   baseline.replace("P01", "P02"), ROW.replace("P01", "P03"))
        self.assertIn("2 pairs, baseline only 0, candidate only 1", data)
        self.assertIn("investigation unaided in both 1, candidate only 0, baseline only 1, neither 0", data)
        self.assertIn("median -21s (pairs unaided in both 1)", data)
        self.assertIn("Exploratory only", data)
        self.assertNotIn("P02", data)

    def test_pairing_requires_five_per_group(self):
        rows = []
        for i in range(15):
            row = ROW.replace("P01", f"P{i + 1:02}").replace(",ai,", f",{score.GROUPS[i // 5]},")
            rows.extend([row, row.replace("candidate", "baseline").replace("1" * 40, "2" * 40)])
        self.assertIn("Planned pairing present", run(*rows))
        rows[-2:] = [r.replace("architect", "ai") for r in rows[-2:]]
        self.assertIn("Exploratory only", run(*rows))

    def test_reject_malformed_or_inconsistent_records(self):
        for extra in (ROW, ROW.replace(",ai,", ",developer,").replace("candidate", "baseline"),
                      ROW.replace("P01", "P02").replace("1" * 40, "2" * 40),
                      ROW.replace("P01", "Ada"), ROW.replace("P01", "P02").replace("179", ""),
                      ROW.replace("P01", "P02").replace(",2,3,", ",4,3,")):
            with self.assertRaises(ValueError):
                run(ROW, extra)
