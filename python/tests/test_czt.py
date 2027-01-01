"""Tests of pyrmathczt: coverage, fixture replay, errors and threads."""

from __future__ import annotations

import asyncio
import doctest
import inspect
import math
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

    def test_all_readme_blocks(self) -> None:
        """Given the README blocks, run the exact source and compare each output."""
        text = (ROOT / "python/README.md").read_text(encoding="utf-8")
        blocks = re.findall(r"^```python\n(.*?)^```", text, re.MULTILINE | re.DOTALL)
        self.assertEqual(len(blocks), 4)
        expected = [
            re.findall(r"^```text\n(.*?)^```", text, re.MULTILINE | re.DOTALL)[0].strip(),
            "InvalidInput step must be from -1 to 1 cycles for each sample",
            "2.000 +- 0.707",
            "[(2+0j), 0j]\n[(2+0j), 0j]\n[(2+0j), (2+0j)]\n[(2+0j), 0j]",
        ]
        for index, (source, output) in enumerate(zip(blocks, expected, strict=True)):
            with self.subTest(block=index):
                self.assertEqual(asyncio.run(self.run_block(source)), output)

    async def run_block(self, source: str) -> str:
        prefix = f"import sys; sys.path.insert(0, {str(ROOT / 'python')!r}); import pyrmathczt\n"
        process = await asyncio.create_subprocess_exec(
            sys.executable, "-I", "-c", prefix + source,
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
        )
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=10)
        self.assertEqual(process.returncode, 0, stderr.decode())
        return stdout.decode().strip()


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

    def test_null_pointer_and_internal_mapping(self) -> None:
        """Given status 4 or 5 from C, then the exception is CztInternalError with that kind."""
        detail = pyrmathczt._Detail()
        for status, kind in ((1, "InvalidInput"), (2, "Length"), (3, "Overflow"),
                             (4, "NullPointer"), (5, "Internal"), (99, "Internal")):
            with self.assertRaises(pyrmathczt.CztError) as caught:
                pyrmathczt._raise(status, detail)
            self.assertEqual(caught.exception.kind, kind)
            if status >= 4:
                self.assertIsInstance(caught.exception, pyrmathczt.CztInternalError)
                self.assertIsInstance(caught.exception, ValueError)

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


class Extensions(unittest.TestCase):
    """Given the fractional, band, batch and uncertainty functions, then they follow the rules."""

    def test_frft_matches_dft_and_inverse(self) -> None:
        x = [complex(math.sin(j), math.cos(j)) for j in range(7)]
        got = pyrmathczt.frft(x, 1 / 7)
        want = pyrmathczt.czt_direct(x, 0.0, 1 / 7, 7)
        self.assertTrue(all(abs(a - b) < 1e-11 for a, b in zip(got, want, strict=True)))
        back = pyrmathczt.frft_inverse(got)
        self.assertTrue(all(abs(a - b) < 1e-11 for a, b in zip(back, x, strict=True)))

    def test_batch_rows_have_the_bits_of_czt(self) -> None:
        x = [complex(j, -j) for j in range(8)]
        got = pyrmathczt.czt_batch(x, 4, 0.1, 0.05, 3)
        want = pyrmathczt.czt(x[:4], 0.1, 0.05, 3) + pyrmathczt.czt(x[4:], 0.1, 0.05, 3)
        self.assertEqual(got, want)

    def test_variances_match_the_direct_sum(self) -> None:
        x = [complex(j, 1) for j in range(6)]
        sigma = [0.1 * (j + 1) for j in range(6)]
        values, var = pyrmathczt.czt(x, 0.0, 0.1, 4, std_dev=sigma)
        self.assertEqual(values, pyrmathczt.czt(x, 0.0, 0.1, 4))
        for k in range(4):
            want = sum(s**2 for s in sigma)  # |e^(i theta)| = 1 for both parts
            self.assertAlmostEqual(var[k][0] + var[k][1], 2 * want, places=9)
        _, zero = pyrmathczt.dtft_band(x, 0.0, 0.1, 4, std_dev=0.0)
        self.assertEqual(zero, [(0.0, 0.0, 0.0)] * 4)

    def test_bad_std_dev_names_std_dev(self) -> None:
        for bad in (-1.0, float("nan"), [0.1, 0.2], "a"):
            with self.assertRaises(pyrmathczt.CztError) as raised:
                pyrmathczt.czt_u([1, 2, 3], bad, 0.0, 0.1, 2)
            self.assertEqual(raised.exception.name, "std_dev")

    def test_u_functions_match_plain_and_reject_bad_std_dev(self) -> None:
        x = [complex(math.sin(j) + 1, math.cos(j)) for j in range(8)]
        real = [math.sin(j) + 1 for j in range(8)]
        cases = [
            (lambda s: pyrmathczt.frft_u(x, s, 0.125), pyrmathczt.frft(x, 0.125)),
            (lambda s: pyrmathczt.dtft_band_u(x, s, 0.0, 0.05, 4),
             pyrmathczt.dtft_band(x, 0.0, 0.05, 4)),
            (lambda s: pyrmathczt.zoom_fft_u(real, s, 0.0, 1.0, 8.0, False, 4),
             pyrmathczt.zoom_fft(real, 0.0, 1.0, 8.0, False, 4)),
        ]
        for run, plain in cases:
            values, var = run(0.25)
            self.assertEqual(values, plain)
            self.assertTrue(all(v[0] >= 0.0 and v[1] >= 0.0 for v in var))
            with self.assertRaises(pyrmathczt.CztInvalidInputError) as raised:
                run(-1.0)
            self.assertEqual(raised.exception.name, "std_dev")

    def test_amplitude_phase_flags_zero(self) -> None:
        with self.assertRaises(pyrmathczt.CztInvalidInputError):
            pyrmathczt.amplitude_phase_u(0, (0.1, 0.1, 0.0))


if __name__ == "__main__":
    unittest.main()
