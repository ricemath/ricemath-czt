"""Given the form table, exercise Python type dispatch and its input limits."""

from __future__ import annotations

import csv
import importlib.util
import inspect
import math
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from typing import Any, get_type_hints
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathczt as czt


def _examples() -> dict:
    """Translate the shared table examples to the public Python signatures."""
    return {
        "frft": ([1, 1], 0.5),
        "frft_inverse": ([2, 0],),
        "dtft_band": ([1.0, 1.0], 0.0, 0.5, 2),
        "czt_direct": ([1, 1], 0.0, 0.5, 2),
        "czt_scratch_len": (2, 2),
        "czt": ([1, 1], 0.0, 0.5, 2),
        "czt_batch": ([1, 1, 1, 1], 2, 0.0, 0.5, 2),
        "czt_spiral": ([1, 1], 1, 0.5, 2),
        "amplitude_phase_u": (10, (0.01, 0.04, 0.0)),
        "band_frequencies": (1.0, 3.0, True, 3),
        "zoom_fft": ([1.0, 0.0], 1.0, 3.0, 8.0, True, 3),
    }


class NumberForms(unittest.TestCase):
    def test_every_f32_example(self) -> None:
        from pyrmathczt._forms import FORMS
        for name, args in _examples().items():
            if FORMS[name][0] == "-":
                continue
            with self.subTest(name=name):
                plain = getattr(czt, name)(*args)
                narrow = getattr(czt, name)(*args, precision=32)
                for left, right in zip(plain, narrow, strict=True):
                    self.assertLessEqual(abs(left - right), 2**-18 * max(1, abs(left)))

    def test_every_integer_and_ratio_example(self) -> None:
        from pyrmathczt._forms import FORMS
        for name, args in _examples().items():
            if FORMS[name][1] == "-":
                continue
            for kind in (int, Fraction):
                converted = [kind(value) if isinstance(value, float) else value for value in args]
                plain = [float(value) if isinstance(value, (int, Fraction)) else value
                         for value in converted]
                for index, value in enumerate(args):
                    if not isinstance(value, float):
                        plain[index] = value
                with self.subTest(name=name, kind=kind):
                    with patch.object(czt, "_call", wraps=czt._call) as called:
                        result = getattr(czt, name)(*converted)
                        self.assertEqual(called.call_args.args[1], "_ratio")
                    self.assertEqual(result, getattr(czt, name)(*plain))
            invalid = list(args)
            scalar = next(i for i, value in enumerate(args) if isinstance(value, float))
            invalid[scalar] = 2**53 + 1
            with self.subTest(name=name), self.assertRaises(czt.CztError):
                getattr(czt, name)(*invalid)

    @unittest.skipUnless(importlib.util.find_spec("numpy"), "optional NumPy is absent")
    def test_numpy_selects_native_f32(self) -> None:
        import numpy as np
        for name, args in _examples().items():
            signature = inspect.signature(getattr(czt, name))
            from pyrmathczt._number_types import Real
            if not any(p.annotation == Real for p in signature.parameters.values()):
                continue
            converted = [np.float32(value) if isinstance(value, float) else value for value in args]
            capture = "_precision" if name == "band_frequencies" else "_call"
            original = getattr(czt, capture)
            with self.subTest(name=name), patch.object(czt, capture, wraps=original) as called:
                narrow = getattr(czt, name)(*converted)
                if capture == "_call":
                    self.assertEqual(called.call_args.args[1], "_f32")
                else:
                    self.assertEqual(called.call_args.args[0], 32)
            self.assertEqual(narrow, getattr(czt, name)(*args, precision=32))

    def test_f32_range_and_hints(self) -> None:
        with self.assertRaises(czt.CztError):
            czt.band_frequencies(0.0, 2.0**128, True, 2, precision=32)
        self.assertIn("Fraction", str(get_type_hints(czt.czt)["start"]))
        self.assertEqual(czt.czt.__module__, czt.__name__)
        self.assertEqual(list(inspect.signature(czt.czt).parameters),
                         ["x", "start", "step", "m", "precision", "std_dev"])
        self.assertTrue(math.isfinite(czt.band_frequencies(0.0, 1.0, True, 2)[1]))

    def test_import_does_not_load_numpy(self) -> None:
        self.assertNotIn("numpy", sys.modules)

    def test_ratio_and_integer(self) -> None:
        for name, args in (("czt", ([1, 1], 0, Fraction(1, 2), 2)),
                           ("czt_direct", ([1, 1], 0, Fraction(1, 2), 2)),
                           ("czt_batch", ([1, 1, 1, 1], 2, 0, Fraction(1, 2), 2)),
                           ("frft", ([1, 1], Fraction(1, 2))),
                           ("zoom_fft", ([1.0, 0.0], 1, 3, 8, True, 3))):
            with self.subTest(name=name):
                plain: list[Any] = [
                    float(a) if isinstance(a, (int, Fraction)) and not isinstance(a, bool)
                    else a for a in args
                ]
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
            self.assertIn(row["function"], _examples())
            if row["ratio"] == "-":
                self.assertIn(f'`{row["function"]}`', (ROOT / "python/README.md").read_text())


if __name__ == "__main__":
    unittest.main(defaultTest=NumberForms.__name__)
