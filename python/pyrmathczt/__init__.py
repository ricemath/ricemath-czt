"""Chirp z-transform and zoom FFT: a ctypes package over the ricemath-czt C library."""

from __future__ import annotations

import ctypes
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any, Final, NoReturn

if TYPE_CHECKING:
    from collections.abc import Iterable

__all__ = [
    "CztError",
    "CztInternalError",
    "CztInvalidInputError",
    "CztLengthError",
    "CztOverflowError",
    "band_frequencies",
    "czt",
    "czt_direct",
    "czt_scratch_len",
    "czt_spiral",
    "zoom_fft",
]


class CztError(Exception):
    """A call that the C library rejected. Fields: `kind`, `name` and `reason`."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        """Keep the kind, the argument name and the reason."""
        super().__init__(f"{kind}: {name}: {reason}")
        self.kind = kind
        self.name = name
        self.reason = reason


class CztInvalidInputError(CztError, ValueError):
    """An argument breaks an input rule."""


class CztLengthError(CztError, ValueError):
    """A length is wrong."""


class CztOverflowError(CztError, OverflowError):
    """A result does not fit."""


class CztInternalError(CztError, ValueError):
    """Any other failure, such as a null pointer."""


class _Detail(ctypes.Structure):
    _fields_ = [
        ("kind", ctypes.c_int32),
        ("name", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 64),
    ]


class _C64(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double)]


class _C32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float)]


def _load() -> ctypes.CDLL:
    names = {"win32": "ricemath_czt_capi.dll", "darwin": "libricemath_czt_capi.dylib"}
    name = names.get(sys.platform, "libricemath_czt_capi.so")
    here = Path(__file__).resolve().parent
    for path in (here / name, here.parents[1] / "target" / "release" / name):
        if path.is_file():
            return ctypes.CDLL(str(path))
    message = f"{name} not found: build the C library first"
    raise OSError(message)


_LIB: Final = _load()
_KINDS: Final[dict[int, tuple[str, type[CztError]]]] = {
    1: ("InvalidInput", CztInvalidInputError),
    2: ("Length", CztLengthError),
    3: ("Overflow", CztOverflowError),
    4: ("NullPointer", CztInternalError),
    5: ("Internal", CztInternalError),
}
_SIZE_T: Final = ctypes.c_size_t


def _raise(status: int, detail: _Detail) -> NoReturn:
    kind, cls = _KINDS.get(status, ("Internal", CztInternalError))
    raise cls(kind, detail.name.decode(errors="replace"), detail.reason.decode(errors="replace"))


def _bad(name: str, reason: str) -> NoReturn:
    kind = "InvalidInput"
    raise CztInvalidInputError(kind, name, reason)


def _precision(precision: int) -> tuple[Any, Any, str]:
    """Return the complex type, the real type and the symbol suffix."""
    if precision == 64:
        return _C64, ctypes.c_double, ""
    if precision == 32:
        return _C32, ctypes.c_float, "_f32"
    return _bad("precision", "must be 32 or 64")


def _real(value: float, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        _bad(name, "must be a real number")
    return float(value)


def _count(value: int, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        _bad(name, "must be a nonnegative integer")
    if value >= 1 << 64:
        message = "does not fit in size_t"
        msg = "Overflow"
        raise CztOverflowError(msg, name, message)
    return value


def _as_complex(value: complex, name: str) -> complex:
    if isinstance(value, bool) or not isinstance(value, (int, float, complex)):
        _bad(name, "must contain numbers")
    return complex(value)


def _complex_array(c_type: Any, values: Iterable[complex]) -> Any:
    items = [_as_complex(v, "x") for v in values]
    array = (c_type * len(items))()
    for i, c in enumerate(items):
        array[i].re = c.real
        array[i].im = c.imag
    return array


def _scratch_len(n: int, m: int) -> int | None:
    out = _SIZE_T()
    detail = _Detail()
    fn = _LIB.rm_czt_czt_scratch_len
    fn.restype = ctypes.c_int32
    status = fn(_SIZE_T(n), _SIZE_T(m), ctypes.byref(out), ctypes.byref(detail))
    return None if status != 0 else int(out.value)


def _scratch_or_zero(n: int, m: int) -> int:
    return 0 if m == 0 else (_scratch_len(n, m) or 0)


def czt_scratch_len(n: int, m: int) -> int | None:
    """Return the scratch size in complex items for `czt`, or None.

    `n` is the input length and `m` the output length, both in items.
    None means that the size is not defined: `n` or `m` is zero, or the size does not fit.

    >>> czt_scratch_len(n=5, m=4)
    16
    """
    return _scratch_len(_count(n, "n"), _count(m, "m"))


def _call(name: str, suffix: str, c_type: Any, args: list[Any], m: int,
          scratch: int | None) -> list[complex]:
    out = (c_type * m)()
    detail = _Detail()
    fn = getattr(_LIB, f"rm_czt_{name}{suffix}")
    fn.restype = ctypes.c_int32
    call_args = [*args, out, _SIZE_T(m)]
    if scratch is not None:
        call_args += [(c_type * scratch)(), _SIZE_T(scratch)]
    call_args.append(ctypes.byref(detail))
    status = fn(*call_args)
    if status != 0:
        _raise(status, detail)
    return [complex(item.re, item.im) for item in out]


def _x_args(c_type: Any, x: Iterable[complex]) -> tuple[list[Any], int]:
    array = _complex_array(c_type, x)
    return [array, _SIZE_T(len(array))], len(array)


def czt_direct(x: Iterable[complex], start: float, step: float, m: int, *,
               precision: int = 64) -> list[complex]:
    """Transform `x` by the defining sum; `start` and `step` are in cycles per sample.

    `m` is the number of output points. `precision` is 64 (`f64`) or 32 (`f32`).

    >>> round(czt_direct(x=[1, 1], start=0.0, step=0.5, m=2)[0].real, 9)
    2.0
    """
    c_type, f_type, suffix = _precision(precision)
    args, _ = _x_args(c_type, x)
    args += [f_type(_real(start, "start")), f_type(_real(step, "step"))]
    return _call("czt_direct", suffix, c_type, args, _count(m, "m"), None)


def czt(x: Iterable[complex], start: float, step: float, m: int, *,
        precision: int = 64) -> list[complex]:
    """Transform `x` quickly by Bluestein's method; the same result as `czt_direct`.

    `start` and `step` are in cycles per sample. `m` is the number of output points.

    >>> round(czt(x=[1, 1], start=0.0, step=0.5, m=2)[0].real, 9)
    2.0
    """
    c_type, f_type, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    args += [f_type(_real(start, "start")), f_type(_real(step, "step"))]
    size = _count(m, "m")
    return _call("czt", suffix, c_type, args, size, _scratch_or_zero(n, size))


def czt_spiral(x: Iterable[complex], a: complex, w: complex, m: int, *,
               precision: int = 64) -> list[complex]:
    """Transform `x` on the spiral `z_k = a * w**-k`; `a` and `w` are nonzero numbers.

    `m` is the number of output points.

    >>> czt_spiral(x=[1, 1], a=1, w=0.5, m=2)
    [(2+0j), (1.5+0j)]
    """
    c_type, _, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    for value, name in ((a, "a"), (w, "w")):
        c = _as_complex(value, name)
        args.append(c_type(c.real, c.imag))
    size = _count(m, "m")
    return _call("czt_spiral", suffix, c_type, args, size, n + _scratch_or_zero(n, size))


def band_frequencies(low: float, high: float, include_high: bool, m: int, *,
                     precision: int = 64) -> list[float]:
    """Return `m` equally spaced frequencies of a band, in the unit of `low` and `high`.

    `include_high` says whether the last point is `high`.

    >>> band_frequencies(low=0.0, high=1.0, include_high=True, m=3)
    [0.0, 0.5, 1.0]
    """
    _, f_type, suffix = _precision(precision)
    size = _count(m, "m")
    out = (f_type * size)()
    detail = _Detail()
    fn = getattr(_LIB, f"rm_czt_band_frequencies{suffix}")
    fn.restype = ctypes.c_int32
    status = fn(f_type(_real(low, "low")), f_type(_real(high, "high")),
                ctypes.c_int32(1 if include_high else 0), out, _SIZE_T(size),
                ctypes.byref(detail))
    if status != 0:
        _raise(status, detail)
    return [float(v) for v in out]


def zoom_fft(x: Iterable[float], low: float, high: float, rate: float, include_high: bool,
             m: int, *, precision: int = 64) -> list[complex]:
    """Transform the real signal `x` in the band from `low` to `high`, in hertz.

    `rate` is the sampling rate in hertz. `m` is the number of output points.

    >>> len(zoom_fft(x=[1.0, 0.0, 0.0, 0.0], low=0.0, high=1.0, rate=4.0, include_high=False, m=3))
    3
    """
    c_type, f_type, suffix = _precision(precision)
    values = [_real(v, "x") for v in x]
    args: list[Any] = [
        (f_type * len(values))(*values), _SIZE_T(len(values)), f_type(_real(low, "low")),
        f_type(_real(high, "high")), f_type(_real(rate, "rate")),
        ctypes.c_int32(1 if include_high else 0),
    ]
    size = _count(m, "m")
    extra = len(values) + _scratch_or_zero(len(values), size)
    return _call("zoom_fft", suffix, c_type, args, size, extra)
