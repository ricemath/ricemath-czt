"""Tests of pyrmathczt: coverage, fixture replay, errors and threads."""

from __future__ import annotations

import doctest
import inspect
import re
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import pyrmathczt


def _pairs(text: str) -> list[complex]:
    numbers = [float(v) for v in text.split(",")] if text else []
    return [complex(numbers[i], numbers[i + 1]) for i in range(0, len(numbers), 2)]


def _rows() -> list[list[str]]:
    lines = (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()
    return [line.split("\t") for line in lines[2:] if line]


def _replay(row: list[str], precision: int) -> tuple[list[complex], list[complex], float, int]:
    name, args, error, value, scale = row[:5]
    assert error == ""
    a = args.split(";")
    v = [float(t) for t in a if "," not in t and t != ""]
    expected = [] if name == "band_frequencies" else _pairs(value)
    if name == "czt":
        x = _pairs(a[3])
        got = pyrmathczt.czt(x, v[0], v[1], int(v[2]), precision=precision)
        size = len(x)
        factor = 32 * (size + 1)
    elif name == "czt_spiral":
        x = _pairs(a[5])
        got = pyrmathczt.czt_spiral(x, complex(v[0], v[1]), complex(v[2], v[3]), int(v[4]),
                                    precision=precision)
        factor = 16 * len(x) * (len(got) + 1)
    elif name == "zoom_fft":
        x = [c.real for c in _pairs(a[5])]
        got = pyrmathczt.zoom_fft(x, v[0], v[1], v[2], v[4] == 1, int(v[3]), precision=precision)
        factor = 32 * (len(x) + 1)
    else:
        freqs = pyrmathczt.band_frequencies(v[0], v[1], int(a[3]) == 1, int(v[2]),
                                            precision=precision)
        got = [complex(f) for f in freqs]
        expected = [complex(t) for t in value.split(",")] if value else []
        return got, expected, v[1] * 4, 1
    return got, expected, float(scale) * factor, 1


class Coverage(unittest.TestCase):
    """Given each public Rust function, then Python has it with hints and a docstring."""

    def test_every_function(self) -> None:
        names = []
        for source in (ROOT / "src").glob("*.rs"):
            names += re.findall(r"^pub fn (\w+)", source.read_text(), re.MULTILINE)
        self.assertGreaterEqual(len(names), 6)
        for name in names:
            function = getattr(pyrmathczt, name)
            self.assertTrue(function.__doc__, name)
            self.assertIn("return", function.__annotations__, name)
            for parameter in inspect.signature(function).parameters:
                self.assertIn(parameter, function.__annotations__, f"{name}.{parameter}")

    def test_docstring_examples(self) -> None:
        self.assertEqual(doctest.testmod(pyrmathczt).failed, 0)


class Fixtures(unittest.TestCase):
    """Given the fixtures, when Python replays them, then the values match the oracle."""

    def test_replay(self) -> None:
        rows = _rows()
        self.assertGreater(len(rows), 90)
        for precision, epsilon in ((64, 2.0**-52), (32, 2.0**-23)):
            for index, row in enumerate(rows):
                got, expected, bound, _ = _replay(row, precision)
                self.assertEqual(len(got), len(expected), f"row {index}")
                for g, e in zip(got, expected, strict=True):
                    self.assertLessEqual(abs(g - e), bound * epsilon, f"row {index} {row[0]}")

    def test_direct_matches_fast(self) -> None:
        x = [complex(i % 3, -i) for i in range(16)]
        direct = pyrmathczt.czt_direct(x, 0.0, 0.0625, 16)
        fast = pyrmathczt.czt(x, 0.0, 0.0625, 16)
        for d, f in zip(direct, fast, strict=True):
            self.assertLess(abs(d - f), 1e-12)

    def test_scratch_len(self) -> None:
        self.assertEqual(pyrmathczt.czt_scratch_len(5, 4), 16)
        self.assertIsNone(pyrmathczt.czt_scratch_len(0, 4))
        self.assertIsNone(pyrmathczt.czt_scratch_len(1 << 63, 1 << 63))


class Errors(unittest.TestCase):
    """Given an input that Rust rejects, then the exception has kind, name and reason."""

    def check(self, call: object, cls: type, kind: str, name: str) -> None:
        with self.assertRaises(cls) as caught:
            call()  # type: ignore[operator]
        error = caught.exception
        self.assertIsInstance(error, pyrmathczt.CztError)
        self.assertEqual((error.kind, error.name), (kind, name))
        self.assertTrue(error.reason)
        self.assertIn(name, str(error))

    def test_rust_errors(self) -> None:
        invalid = pyrmathczt.CztInvalidInputError
        self.check(lambda: pyrmathczt.czt_direct([1], float("nan"), 0.0, 1), invalid,
                   "InvalidInput", "start")
        self.check(lambda: pyrmathczt.czt([1], 0.0, 2.0, 1), invalid, "InvalidInput", "step")
        self.check(lambda: pyrmathczt.czt_spiral([1], 0, 1, 1), invalid, "InvalidInput", "a")
        self.check(lambda: pyrmathczt.band_frequencies(-1.0, 1.0, True, 3), invalid,
                   "InvalidInput", "low")
        self.check(lambda: pyrmathczt.zoom_fft([1.0], 0.0, 1.0, 0.0, False, 3), invalid,
                   "InvalidInput", "rate")
        self.check(lambda: pyrmathczt.czt_direct([], 0.0, 0.0, 1), pyrmathczt.CztLengthError,
                   "Length", "x")

    def test_python_side_errors(self) -> None:
        invalid = pyrmathczt.CztInvalidInputError
        self.check(lambda: pyrmathczt.czt([1], 0.0, 0.0, -1), invalid, "InvalidInput", "m")
        self.check(lambda: pyrmathczt.czt([1], 0.0, 0.0, 1, precision=16), invalid,
                   "InvalidInput", "precision")
        self.check(lambda: pyrmathczt.czt([1], 0.0, 0.0, 1 << 70), OverflowError,
                   "Overflow", "m")

    def test_value_error(self) -> None:
        with self.assertRaises(ValueError):
            pyrmathczt.czt([1], 0.0, 2.0, 1)


class Threads(unittest.TestCase):
    """Given 4 threads, when each calls the library, then every result is the same."""

    def test_four_threads(self) -> None:
        x = [complex(i, -i) for i in range(32)]
        expected = pyrmathczt.czt(x, 0.1, 0.01, 40)
        with ThreadPoolExecutor(max_workers=4) as pool:
            results = list(pool.map(lambda _: pyrmathczt.czt(x, 0.1, 0.01, 40), range(40)))
        self.assertTrue(all(r == expected for r in results))


CASES = (Coverage, Fixtures, Errors, Threads)

if __name__ == "__main__":
    unittest.main()
