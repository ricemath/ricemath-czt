"""Given the form table, exercise Python type dispatch and its input limits."""

from __future__ import annotations

import csv
import sys
import unittest
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathczt as czt


class NumberForms(unittest.TestCase):
    def test_ratio_and_integer(self) -> None:
        for name, args in (("czt", ([1, 1], 0, Fraction(1, 2), 2)),
                           ("czt_direct", ([1, 1], 0, Fraction(1, 2), 2)),
                           ("czt_batch", ([1, 1, 1, 1], 2, 0, Fraction(1, 2), 2)),
                           ("frft", ([1, 1], Fraction(1, 2))),
                           ("zoom_fft", ([1.0, 0.0], 1, 3, 8, True, 3))):
            with self.subTest(name=name):
                plain = [float(a) if isinstance(a, (int, Fraction)) and not isinstance(a, bool)
                         else a for a in args]
                if name in {"czt", "czt_direct", "czt_batch", "zoom_fft"}:
                    plain[-1] = args[-1]
                if name == "czt_batch":
                    plain[1] = args[1]
                self.assertEqual(getattr(czt, name)(*args), getattr(czt, name)(*plain))
        self.assertEqual(czt.czt([1], 0, 0, 1), czt.czt([1], 0.0, 0.0, 1))

    def test_rounded_integer_limit(self) -> None:
        for start, step in ((2**53 + 1, 0), (2**53 + 1, 0.0),
                            (Fraction(2**53 + 1), Fraction(0))):
            with self.subTest(start=start, step=step), self.assertRaises(czt.CztError):
                czt.czt([1], start, step, 1)

    def test_zero_denominator_and_bool(self) -> None:
        with self.assertRaises(ZeroDivisionError):
            czt.frft([1], Fraction(1, 0))
        with self.assertRaises(czt.CztError):
            czt.frft([1], True)

    def test_table_coverage(self) -> None:
        from pyrmathczt._forms import FORMS
        with (ROOT / "docs/number-forms.tsv").open() as source:
            rows = list(csv.DictReader(source, delimiter="\t"))
        for row in rows:
            self.assertEqual(FORMS[row["function"]], (row["f32"], row["ratio"], row["integer"]))


if __name__ == "__main__":
    unittest.main()
