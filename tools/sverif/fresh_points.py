"""Write tests/sverif/generated/fresh_points.tsv: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH].

Fresh oracle points for the public functions. It reuses the helpers of tools/oracle/gen_fixtures.py
(read only) and sums the definition with mpmath at 50 digits. It never calls the crate.
Every input is a dyadic number with few bits, so that it is exact in f32 and in f64.
Columns: function, args, oracle, upstream, scale. The upstream column holds the value of
scipy.signal.czt when --upstream-src names a scipy tree (route X), else a dash.
"""

import argparse
import datetime
import importlib.util
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location("gen_fixtures", ROOT / "tools" / "oracle" / "gen_fixtures.py")
oracle = importlib.util.module_from_spec(_SPEC)
sys.modules["gen_fixtures"] = oracle
_SPEC.loader.exec_module(oracle)

mp = oracle.mp
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
CHANCE = random.Random(20261226)


def signal(n: int) -> list[complex]:
    """Give n samples with parts that are multiples of 1/32."""
    return [complex(CHANCE.randint(-64, 64) / 32, CHANCE.randint(-64, 64) / 32) for _ in range(n)]


def real_signal(n: int) -> list[complex]:
    """Give n real samples with parts that are multiples of 1/32."""
    return [complex(CHANCE.randint(-64, 64) / 32, 0) for _ in range(n)]


def total(x: list[complex], points: list) -> tuple[list[complex], float]:
    """Sum x[n] z^n at each point and give the values and the error scale."""
    out = [mp.fsum(mp.mpc(v) * z**n for n, v in enumerate(x)) for z in points]
    most = max(1, *(abs(z) for z in points))
    size = mp.fsum(abs(mp.mpc(v)) * most**n for n, v in enumerate(x))
    return [complex(v) for v in out], float(size)


def fixture_keys() -> set[tuple]:
    """Give the input rows of the fixtures, rounded to f64 and to f32."""
    def f32(v: float) -> float:
        return struct.unpack("<f", struct.pack("<f", v))[0]

    keys = set()
    for line in (ROOT / "tests" / "fixtures" / "values.tsv").read_text().splitlines()[2:]:
        c = line.split("\t")
        flat = [float(t) for part in c[1].split(";") for t in part.split(",") if t]
        keys.add((c[0], tuple(flat)))
        keys.add((c[0], tuple(f32(v) for v in flat)))
    return keys


def parse(args: str) -> tuple:
    """Give the flat numbers of an argument text."""
    return tuple(float(t) for part in args.split(";") for t in part.split(",") if t)


def upstream(src: str | None):
    """Give scipy.signal.czt, or None when no copy is named or importable."""
    if not src:
        return None, "none"
    sys.path.insert(0, src)
    try:
        import scipy
        import scipy.signal as sig
    except ImportError:
        print("SKIPPED: scipy is not importable from --upstream-src", file=sys.stderr)
        return None, "none"
    return sig.czt, scipy.__version__


def main() -> None:
    """Make the file."""
    cli = argparse.ArgumentParser()
    cli.add_argument("--upstream-src", default=None)
    czt_up, up_version = upstream(cli.parse_args().upstream_src)
    mp.mp.dps = 50
    rows: list[tuple[str, str, str, str, str]] = []

    def emit(name: str, args: list, values: list, scale: float | None, up: str = "-") -> None:
        text = oracle.text
        digits = ",".join(format(float(v), ".16e") for v in values)
        rows.append((name, ";".join(text(a) for a in args), digits, up, "" if scale is None else repr(scale)))

    def up_value(x: list[complex], m: int, w: complex, a: complex) -> str:
        if czt_up is None:
            return "-"
        got = czt_up(x, m, w, a)
        return ",".join(format(float(p), ".16e") for v in got for p in (v.real, v.imag))

    arcs = (
        (0.0625, 0.03125, 5, 7),
        (0.9990234375, -0.0009765625, 6, 9),
        (-1.0, 1.0, 9, 8),
        (0.0, 0.0009765625, 8, 8),
        (0.5, -0.9990234375, 9, 9),
        (-0.25, 0.0078125, 33, 32),
    )
    for start, step, n, m in arcs:
        x = signal(n)
        pts = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
        out, size = total(x, pts)
        up = up_value(x, m, complex(mp.expjpi(-2 * step)), complex(mp.expjpi(2 * start)))
        emit("czt", [start, step, m, oracle.pairs(x)], oracle.pairs(out), size, up)

    spirals = (
        (0.75 + 0.25j, 0 + 1j, 5, 6),
        (1 + 0j, -1 + 0j, 7, 4),
        (0.875 + 0j, 0.5 + 0.5j, 6, 8),
        (1.0625 + 0j, 0.875 - 0.25j, 4, 5),
        (1 - 0.5j, 1.0625 + 0.0625j, 5, 6),
        (0.5 + 0.5j, 1.125 + 0j, 9, 3),
    )
    for a, w, n, m in spirals:
        x = signal(n)
        pts = [mp.mpc(w) ** k / mp.mpc(a) for k in range(m)]
        out, size = total(x, pts)
        up = up_value(x, m, w, a)
        emit("czt_spiral", [a.real, a.imag, w.real, w.imag, m, oracle.pairs(x)], oracle.pairs(out), size, up)

    bands = (
        (0.0, 8.0, 16.0, 7, 1, 11),
        (1.0, 16.0, 16.0, 6, 0, 9),
        (0.0, 16.0, 16.0, 16, 0, 16),
        (2.5, 2.75, 32.0, 4, 1, 5),
        (0.25, 0.5, 1.0, 5, 0, 7),
        (3.0, 4.0, 8.0, 1, 0, 6),
    )
    for low, high, rate, m, last, n in bands:
        step = (mp.mpf(high) - low) / (m - 1 if last and m > 1 else m)
        freqs = [float(low + k * step) for k in range(m)]
        emit("band_frequencies", [low, high, m, last], freqs, None)
        x = real_signal(n)
        pts = [mp.expjpi(-2 * ((low + k * step) / rate)) for k in range(m)]
        out, size = total(x, pts)
        emit("zoom_fft", [low, high, rate, m, last, oracle.pairs(x)], oracle.pairs(out), size)

    for alpha, n in ((0.0625, 7), (-0.9990234375, 5), (1.0, 6), (0.125, 8), (0.015625, 17)):
        x = signal(n)
        pts = [mp.expjpi(-2 * k * mp.mpf(alpha)) for k in range(n)]
        out, size = total(x, pts)
        emit("frft", [alpha, oracle.pairs(x)], oracle.pairs(out), size)

    for start, step, n, m in ((0.0625, 0.03125, 6, 5), (-1.0, 0.9990234375, 5, 7), (0.5, 0.0, 9, 3)):
        x = real_signal(n)
        pts = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
        out, size = total(x, pts)
        emit("dtft_band", [start, step, m, [v.real for v in x]], oracle.pairs(out), size)

    taken = fixture_keys()
    kept = []
    for r in rows:
        key = (r[0], parse(r[1]))
        if key in taken:
            print(f"SKIPPED row: {r[0]} equals a fixture row", file=sys.stderr)
            continue
        kept.append(r)
    today = datetime.date.today().isoformat()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {mp.__version__} upstream {up_version}"
    lines = [head, "function\targs\toracle\tupstream\tscale", *("\t".join(r) for r in kept)]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
