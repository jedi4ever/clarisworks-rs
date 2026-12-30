import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path

from code_coverage import (
    check,
    format_baseline,
    main,
    parse_baseline,
    summary_line,
)
from coverage_counts import Coverage, by_crate, line_counts


def file(name, covered_lines, missed_lines):
    """A file whose given lines each start one counted region (count 1 or 0)."""
    lines = [(n, 1) for n in covered_lines] + [(n, 0) for n in missed_lines]
    segments = []
    for line, count in sorted(lines):
        segments += [[line, 1, count, True, True, False], [line, 9, 0, False, False, False]]
    regions = [[line, 1, line, 9, count, 0, 0, 0] for line, count in lines]
    return {"filename": name, "segments": segments}, {"filenames": [name], "regions": regions}


def export(*files):
    """An llvm-cov JSON export of the given files, one function each."""
    return {
        "type": "llvm.coverage.json.export",
        "data": [{"files": [f for f, _ in files], "functions": [g for _, g in files]}],
    }


class ByCrateTest(unittest.TestCase):
    def test_adds_up_the_files_of_each_crate_and_leaves_out_other_files(self):
        data = export(
            file("/w/crates/clarisworks/src/a.rs", [1, 2, 3], [4]),
            file("/w/crates/clarisworks/src/b.rs", [1], []),
            file("/w/crates/cwk-cli/src/main.rs", [1], [2]),
            file("/home/u/.cargo/registry/src/x/lib.rs", [], [1]),
        )
        crates = by_crate(data)
        self.assertEqual(sorted(crates), ["clarisworks", "cwk-cli"])
        self.assertEqual(crates["clarisworks"], Coverage(5, 4, 5, 4))
        self.assertAlmostEqual(crates["cwk-cli"].line_percent, 50.0)

    def test_a_span_run_by_any_copy_of_its_function_is_covered(self):
        unit_copy = file("/w/crates/clarisworks/src/a.rs", [1], [2])
        other_copy = file("/w/crates/clarisworks/src/a.rs", [2], [1])
        data = export(unit_copy)
        data["data"][0]["functions"].append(other_copy[1])
        self.assertEqual(by_crate(data)["clarisworks"].regions_covered, 2)

    def test_leaves_out_regions_of_files_the_export_left_out(self):
        data = export(file("/w/crates/clarisworks/src/a.rs", [1], []))
        data["data"][0]["functions"].append(file("/w/crates/clarisworks/src/a_test.rs", [1, 2], [])[1])
        self.assertEqual(by_crate(data)["clarisworks"].regions, 1)


class LineCountsTest(unittest.TestCase):
    def test_follows_llvm_line_rules(self):
        segments = [
            [1, 1, 5, True, True, False],  # a region run 5 times starts on line 1, runs into 2
            [3, 1, 0, True, True, False],  # one never run starts inside it: line 3 still ran
            [4, 1, 0, False, True, False],  # a skipped region: lines 4 and 5 are not code
            [6, 1, 0, True, True, True],  # a gap region with a count: line 6 is code, not run
        ]
        self.assertEqual(line_counts(segments), (4, 3))


class BaselineTest(unittest.TestCase):
    def test_round_trips_with_two_decimals(self):
        crates = {"clarisworks": Coverage(3, 2, 3, 1), "cwk-cli": Coverage(1, 1, 1, 1)}
        text = format_baseline(crates)
        self.assertTrue(text.startswith("# "))
        self.assertIn("clarisworks 66.67 33.33\n", text)
        self.assertEqual(parse_baseline(text), {"clarisworks": (66.67, 33.33), "cwk-cli": (100.0, 100.0)})

    def test_a_summary_line_names_the_library_crates(self):
        crates = {
            "clarisworks": Coverage(100, 99, 10, 9),
            "clarisworks-render": Coverage(100, 98, 10, 9),
            "cwk-cli": Coverage(100, 50, 10, 5),
        }
        self.assertEqual(
            summary_line(crates),
            "Code coverage (lines): clarisworks 99.0 %, clarisworks-render 98.0 %, cwk-cli 50.0 %",
        )


class CheckTest(unittest.TestCase):
    baseline = {"clarisworks": (98.0, 92.0), "cwk-cli": (90.0, 85.0)}

    def test_passes_at_or_above_the_baseline_and_within_the_tolerance(self):
        crates = {"clarisworks": Coverage(1000, 979, 100, 92), "cwk-cli": Coverage(10, 9, 20, 17)}
        self.assertEqual(check(crates, self.baseline, tolerance=0.1), [])

    def test_reports_each_drop_and_each_crate_missing_from_the_run(self):
        crates = {"clarisworks": Coverage(1000, 970, 100, 90)}
        problems = check(crates, self.baseline, tolerance=0.1)
        self.assertEqual(
            problems,
            [
                "clarisworks: lines 97.00 % < baseline 98.00 %",
                "clarisworks: regions 90.00 % < baseline 92.00 %",
                "cwk-cli: not measured",
            ],
        )


class CommandLineTest(unittest.TestCase):
    def test_writes_then_checks_a_baseline(self):
        quiet = contextlib.redirect_stdout(io.StringIO())
        with tempfile.TemporaryDirectory() as tmp, quiet, contextlib.redirect_stderr(io.StringIO()):
            report = Path(tmp, "coverage.json")
            report.write_text(json.dumps(export(file("/w/crates/clarisworks/src/a.rs", range(1, 10), [10]))))
            baseline = Path(tmp, "baseline.txt")
            self.assertEqual(main([str(report), "--write-baseline", str(baseline)]), 0)
            self.assertIn("clarisworks 90.00 90.00", baseline.read_text())
            self.assertEqual(main([str(report), "--baseline", str(baseline)]), 0)
            report.write_text(json.dumps(export(file("/w/crates/clarisworks/src/a.rs", range(1, 9), [9, 10]))))
            self.assertEqual(main([str(report), "--baseline", str(baseline)]), 1)


if __name__ == "__main__":
    unittest.main()
