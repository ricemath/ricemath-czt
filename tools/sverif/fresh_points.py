"""Write tests/sverif/generated/fresh_points.tsv.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--check]

Fresh oracle points for the public functions. The script reuses the helpers of
tools/oracle/gen_fixtures.py (read only) and sums the definition with mpmath at 50 digits.
It never calls the crate. Every input is a dyadic number with few bits, so that it is exact
in f32 and in f64. Columns: function, args, oracle, upstream, scale. The upstream column
holds the value of scipy.signal.czt when --upstream-src names a scipy tree (route X),
else a dash.
"""

import argparse
import importlib
import importlib.util
import struct
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location(
    "gen_fixtures", ROOT / "tools" / "oracle" / "gen_fixtures.py"
)
if _SPEC is None or _SPEC.loader is None:
    sys.exit("cannot load tools/oracle/gen_fixtures.py")
oracle = importlib.util.module_from_spec(_SPEC)
sys.modules["gen_fixtures"] = oracle
_SPEC.loader.exec_module(oracle)

mp = oracle.mp
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
ROWS: list[tuple[str, ...]] = []
STATE = {"seed": 20261226, "upstream": None}


def draw() -> int:
    """Give the next count of 1/32 in -64..64 (a small LCG with a fixed seed)."""
    STATE["seed"] = (STATE["seed"] * 1664525 + 1013904223) % 2**32
    return (STATE["seed"] >> 8) % 129 - 64


def signal(n: int, *, real: bool = False) -> list[complex]:
    """Give n samples with parts that are multiples of 1/32."""
    return [complex(draw() / 32, 0 if real else draw() / 32) for _ in range(n)]


def total(x: list[complex], points: list) -> tuple[list[complex], float]:
    """Sum x[n] z^n at each point and give the values and the error scale."""
    out = [mp.fsum(mp.mpc(v) * z**n for n, v in enumerate(x)) for z in points]
    most = max(1, *(abs(z) for z in points))
    size = mp.fsum(abs(mp.mpc(v)) * most**n for n, v in enumerate(x))
    return [complex(v) for v in out], float(size)


def to_f32(v: float) -> float:
    """Round a float to f32."""
    return struct.unpack("<f", struct.pack("<f", v))[0]


def flat_numbers(args: str) -> tuple:
    """Give the flat numbers of an argument text."""
    return tuple(float(t) for part in args.split(";") for t in part.split(",") if t)


def fixture_keys() -> set[tuple]:
    """Give the input rows of the fixtures, rounded to f64 and to f32."""
    keys = set()
    text = (ROOT / "tests" / "fixtures" / "values.tsv").read_text()
    for line in text.splitlines()[2:]:
        c = line.split("\t")
        flat = flat_numbers(c[1])
        keys.add((c[0], flat))
        keys.add((c[0], tuple(to_f32(v) for v in flat)))
    return keys


def find_upstream(src: str | None) -> tuple[Callable | None, str]:
    """Give scipy.signal.czt and the scipy version, or None and `none`."""
    if not src:
        return None, "none"
    sys.path.insert(0, src)
    try:
        scipy = importlib.import_module("scipy")
        signal_module = importlib.import_module("scipy.signal")
    except ImportError:
        print(
            "MISSING TOOL: python module scipy (from --upstream-src)", file=sys.stderr
        )
        raise SystemExit(1) from None
    return signal_module.czt, scipy.__version__


def emit(
    name: str, args: list, values: list, scale: float | None, up: str = "-"
) -> None:
    """Add one row."""
    digits = ",".join(format(float(v), ".16e") for v in values)
    joined = ";".join(oracle.text(a) for a in args)
    ROWS.append((name, joined, digits, up, "" if scale is None else repr(scale)))


def up_value(x: list[complex], m: int, w: complex, a: complex) -> str:
    """Give the scipy.signal.czt value, or a dash."""
    czt_up = STATE["upstream"]
    if czt_up is None:
        return "-"
    got = czt_up(x, m, w, a)
    return ",".join(format(float(p), ".16e") for v in got for p in (v.real, v.imag))


def arc_rows() -> None:
    """Rows of czt: inside the range, at both range ends and at the Bluestein sizes."""
    arcs = (
        (0.0625, 0.03125, 5, 7),
        (0.9990234375, -0.0009765625, 6, 9),
        (-1.0, 1.0, 9, 8),
        (0.0, 0.0009765625, 8, 8),
        (0.5, -0.9990234375, 9, 9),
        (-0.25, 0.0078125, 33, 32),
    )
    for start, step, n, m in (
        *arcs,
        *(
            (draw() / 64, draw() / 64, 3 + k % 9, 2 + k % 11)
            for k in range(20 - len(arcs))
        ),
    ):
        x = signal(n)
        pts = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
        out, size = total(x, pts)
        w, a = complex(mp.expjpi(-2 * step)), complex(mp.expjpi(2 * start))
        args = [start, step, m, oracle.pairs(x)]
        emit("czt", args, oracle.pairs(out), size, up_value(x, m, w, a))
        emit("czt_batch", args, oracle.pairs(out), size)


def large_phase_rows() -> None:
    """Sparse inputs exercise large chirp phases without a quadratic oracle run."""
    for n in (4096, 65536):
        for step, start in (
            (s, t)
            for s in (1 - 2**-20, -1 + 2**-20)
            for t in (0.3125, -0.6875, 0.125, 0.4375, -0.1875)
        ):
            m = 9
            indices = [n // 2 - 1, n - 1]
            x = signal(len(indices))
            values = []
            for k in range(m):
                frequency = mp.mpf(start) + k * mp.mpf(step)
                value = mp.fsum(
                    mp.mpc(v) * mp.expjpi(-2 * j * frequency)
                    for j, v in zip(indices, x, strict=True)
                )
                values.extend((value.real, value.imag))
            size = float(mp.fsum(abs(mp.mpc(v)) for v in x))
            emit(
                "large_phase",
                [n, start, step, m, indices, oracle.pairs(x)],
                values,
                size,
            )


def spiral_rows() -> None:
    """Rows of czt_spiral with abs(w) = 1, below 1 and above 1."""
    spirals = (
        (0.75 + 0.25j, 0 + 1j, 5, 6),
        (1 + 0j, -1 + 0j, 7, 4),
        (0.875 + 0j, 0.5 + 0.5j, 6, 8),
        (1.0625 + 0j, 0.875 - 0.25j, 4, 5),
        (1 - 0.5j, 1.0625 + 0.0625j, 5, 6),
        (0.5 + 0.5j, 1.125 + 0j, 9, 3),
    )
    for a, w, n, m in (
        *spirals,
        *(
            (
                1 + draw() / 256 + 0.25j,
                1 + draw() / 1024 + 0.03125j,
                3 + k % 5,
                2 + k % 7,
            )
            for k in range(14)
        ),
    ):
        x = signal(n)
        pts = [mp.mpc(w) ** k / mp.mpc(a) for k in range(m)]
        out, size = total(x, pts)
        args = [a.real, a.imag, w.real, w.imag, m, oracle.pairs(x)]
        emit("czt_spiral", args, oracle.pairs(out), size, up_value(x, m, w, a))


def band_rows() -> None:
    """Rows of band_frequencies and zoom_fft, with and without the high end."""
    bands = (
        (0.0, 8.0, 16.0, 7, 1, 11),
        (1.0, 16.0, 16.0, 6, 0, 9),
        (0.0, 16.0, 16.0, 16, 0, 16),
        (2.5, 2.75, 32.0, 4, 1, 5),
        (0.25, 0.5, 1.0, 5, 0, 7),
        (3.0, 4.0, 8.0, 1, 0, 6),
    )
    for low, high, rate, m, last, n in (
        *bands,
        *((k / 32, 2 + k / 16, 8.0, 2 + k % 9, k % 2, 3 + k % 7) for k in range(14)),
    ):
        step = (mp.mpf(high) - low) / (m - 1 if last and m > 1 else m)
        freqs = [float(low + k * step) for k in range(m)]
        emit("band_frequencies", [low, high, m, last], freqs, None)
        x = signal(n, real=True)
        pts = [mp.expjpi(-2 * ((low + k * step) / rate)) for k in range(m)]
        out, size = total(x, pts)
        args = [low, high, rate, m, last, oracle.pairs(x)]
        emit("zoom_fft", args, oracle.pairs(out), size)


def band_transform_rows() -> None:
    """Rows of frft and dtft_band."""
    alphas = ((0.0625, 7), (-0.9990234375, 5), (1.0, 6), (0.125, 8), (0.015625, 17))
    for alpha, n in (*alphas, *((draw() / 64, 3 + k) for k in range(15))):
        x = signal(n)
        pts = [mp.expjpi(-2 * k * mp.mpf(alpha)) for k in range(n)]
        out, size = total(x, pts)
        emit("frft", [alpha, oracle.pairs(x)], oracle.pairs(out), size)
    bands = ((0.0625, 0.03125, 6, 5), (-1.0, 0.9990234375, 5, 7), (0.5, 0.0, 9, 3))
    for start, step, n, m in (
        *bands,
        *((draw() / 64, draw() / 64, 3 + k % 9, 2 + k % 11) for k in range(17)),
    ):
        x = signal(n, real=True)
        pts = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
        out, size = total(x, pts)
        args = [start, step, m, [v.real for v in x]]
        emit("dtft_band", args, oracle.pairs(out), size)


def direct_rows() -> None:
    """Rows of czt_direct: the same sum as czt, at other shapes, and the DFT case."""
    arcs = (
        (0.125, 0.0625, 17, 5),
        (-0.5, 0.25, 5, 17),
        (0.0, 0.125, 8, 8),
        (0.0, 0.0625, 16, 16),
        (0.75, -0.015625, 1, 9),
        (0.3125, 0.1875, 9, 1),
    )
    for start, step, n, m in (
        *arcs,
        *(
            (draw() / 64, draw() / 64, 3 + k % 9, 2 + k % 11)
            for k in range(20 - len(arcs))
        ),
    ):
        x = signal(n)
        pts = [mp.expjpi(-2 * (mp.mpf(start) + k * mp.mpf(step))) for k in range(m)]
        out, size = total(x, pts)
        emit("czt_direct", [start, step, m, oracle.pairs(x)], oracle.pairs(out), size)


def variance_rows(
    names: tuple[str, ...] = ("czt_u", "frft_u", "dtft_band_u", "zoom_fft_u"),
    *,
    scalar: bool = False,
) -> None:
    """Sum component variances with the squared real and imaginary kernels."""
    for name in names:
        for k in range(20):
            n, m = 3 + k % 9, 2 + k % 11
            start, step = mp.mpf(k) / 64, mp.mpf(1 + k % 3) / 64
            if name == "frft_u":
                start, m = mp.mpf(0), n
            real = name in ("zoom_fft_u", "dtft_band_real_u")
            x = signal(n, real=real)
            sig = [
                complex(abs(draw()) / 32, 0 if real else abs(draw()) / 32)
                for _ in range(n)
            ]
            if scalar:
                sig = [complex((k + 1) / 32, 0 if real else (k + 1) / 32)] * n
            values = []
            for j in range(m):
                vr = vi = cv = mp.mpf(0)
                for i, sd in enumerate(sig):
                    th = 2 * mp.pi * i * (start + j * step)
                    c, sn = mp.cos(th), mp.sin(th)
                    vr += sd.real**2 * c * c + sd.imag**2 * sn * sn
                    vi += sd.real**2 * sn * sn + sd.imag**2 * c * c
                    cv += (sd.imag**2 - sd.real**2) * sn * c
                values += [vr, vi, cv]
            size = float(mp.fsum(abs(sd) ** 2 for sd in sig)) or 1.0
            args = [start, step, m, oracle.pairs(x), oracle.pairs(sig)]
            pts = [mp.expjpi(-2 * (start + j * step)) for j in range(m)]
            out, value_scale = total(x, pts)
            emit(name, args, [*oracle.pairs(out), *values], max(size, value_scale))


def additional_rows() -> None:
    """Independent inverse sums and first order amplitude/phase derivatives."""
    for k in range(20):
        n = 2 + k
        x = signal(n)
        pts = [mp.expjpi(mp.mpf(2) * j / n) for j in range(n)]
        out = [mp.fsum(mp.mpc(v) * z**i for i, v in enumerate(x)) / n for z in pts]
        size = float(mp.fsum(abs(mp.mpc(v)) for v in x) / n)
        emit("frft_inverse", [oracle.pairs(x)], oracle.pairs(out), size)
        re, im = mp.mpf(2 + k) / 2, mp.mpf(k - 10) / 8
        vr, vi, cov = mp.mpf(1) / 64, mp.mpf(1) / 32, mp.mpf(k - 10) / 2048
        r2 = re * re + im * im
        amplitude = mp.sqrt((re * re * vr + im * im * vi + 2 * re * im * cov) / r2)
        phase = mp.sqrt((im * im * vr + re * re * vi - 2 * re * im * cov) / r2**2)
        emit("amplitude_phase_u", [re, im, vr, vi, cov], [amplitude, phase], 1.0)


def main() -> None:
    """Make the file."""
    cli = argparse.ArgumentParser()
    cli.add_argument("--upstream-src", default=None)
    cli.add_argument("--check", action="store_true")
    args = cli.parse_args()
    STATE["upstream"], up_version = find_upstream(args.upstream_src)
    with mp.workdps(50):
        for group in (
            arc_rows,
            spiral_rows,
            band_rows,
            band_transform_rows,
            direct_rows,
            variance_rows,
            additional_rows,
            large_phase_rows,
        ):
            group()
        variance_rows(("dtft_band_real_u",))
    # Every row has a distinct numeric input, including the band grids.
    keys = [(r[0], flat_numbers(r[1])) for r in ROWS]
    if len(keys) != len(set(keys)):
        sys.exit("duplicate fresh input")
    taken = fixture_keys()
    kept = []
    for r in ROWS:
        if (r[0], flat_numbers(r[1])) in taken or (
            r[0],
            tuple(to_f32(v) for v in flat_numbers(r[1])),
        ) in taken:
            print(f"SKIPPED row: {r[0]} equals a fixture row", file=sys.stderr)
        else:
            kept.append(r)
    head = (
        f"# generator: tools/sverif/fresh_points.py "
        f"mpmath {mp.__version__} upstream {up_version}"
    )
    names = "function\targs\toracle\tupstream\tscale"
    lines = [head, names, *("\t".join(r) for r in kept)]
    data = ("\n".join(lines) + "\n").encode("utf-8")
    if args.check:
        if OUT.read_bytes() != data:
            sys.exit("fresh points: byte replay FAILED")
        print("fresh points: byte replay PASS")
    else:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_bytes(data)


if __name__ == "__main__":
    main()
