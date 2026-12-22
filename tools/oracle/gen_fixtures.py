"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator sums the definition with mpmath at 50 digits.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import platform
import random
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 50


def signals() -> list[list[complex]]:
    """Give short inputs whose parts are exact in f32."""
    chance = random.Random(11)
    found = [[1 + 0j], [1 + 0j, -1 + 0j], [complex(i % 3, -(i % 5)) for i in range(17)]]
    parts = [chance.randint(-64, 64) / 32 for _ in range(100)]
    whole = [complex(re, im) for re, im in zip(parts[::2], parts[1::2], strict=True)]
    return found + [whole[:n] for n in (3, 8, 13, 32, 50)]


def pairs(values: list[complex]) -> list[float]:
    """Give real and imaginary parts one after the other."""
    return [p for v in values for p in (float(v.real), float(v.imag))]


def add(name: str, args: list[object], x: list[complex], points: list[mp.mpc]) -> None:
    """Sum x[n] z^n at each point with 50 digits, and add the row."""
    out = [mp.fsum(mp.mpc(v) * z**n for n, v in enumerate(x)) for z in points]
    most = max(1, *(abs(z) for z in points))
    size = mp.fsum(abs(mp.mpc(v)) * most**n for n, v in enumerate(x))
    row(name, [*args, pairs(x)], pairs([complex(v) for v in out]), scale=repr(float(size)))


def arcs() -> None:
    """Transform on an arc of the unit circle: start and step in cycles for each sample."""
    cases = ((0.0, 1 / 16, 16), (0.125, 1 / 256, 20), (-0.5, -1 / 64, 5), (1.0, 0.0, 1))
    for x in signals():
        for start, step, m in cases:
            points = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
            add("czt", [start, step, m], x, points)


def spirals() -> None:
    """Transform on a spiral: z_k = a w^(-k), so the sum is of x[n] z_k^(-n)."""
    cases = (
        (1 + 0j, 0.75 - 0.5j, 6),
        (0.875 + 0.25j, 1.0 - 0.125j, 9),
        (1.125 + 0j, 0.5 + 0.8125j, 4),
    )
    for x in signals()[:6]:
        for a, w, m in cases:
            points = [mp.mpc(w) ** k / mp.mpc(a) for k in range(m)]
            add("czt_spiral", [a.real, a.imag, w.real, w.imag, m], x, points)


def bands() -> None:
    """Look at a frequency band of a real signal: m points from low to high."""
    cases = ((1.0, 3.0, 16.0, 9, 1), (0.0, 8.0, 16.0, 16, 0), (2.5, 2.75, 32.0, 5, 1))
    for x in signals():
        real = [complex(v.real, 0) for v in x]
        for low, high, rate, m, last in cases:
            step = (mp.mpf(high) - low) / (m - 1 if last else m)
            turns = [(low + k * step) / rate for k in range(m)]
            row("band_frequencies", [low, high, m, last], [float(low + k * step) for k in range(m)])
            add("zoom_fft", [low, high, rate, m, last], real, [mp.expjpi(-2 * t) for t in turns])


GROUPS = (arcs, spirals, bands)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
