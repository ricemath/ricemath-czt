"""Chirp z-transform and zoom FFT: a ctypes package over the ricemath-czt C library."""

from __future__ import annotations

import ctypes
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any, Final, NoReturn

from ._forms import register as _register
from ._number_types import Ratio, Real
from ._number_types import is_float32 as _is_float32

if TYPE_CHECKING:
    from collections.abc import Iterable

__all__ = [
    "CztError",
    "CztInternalError",
    "CztInvalidInputError",
    "CztLengthError",
    "CztOverflowError",
    "amplitude_phase_u",
    "band_frequencies",
    "czt",
    "czt_batch",
    "czt_direct",
    "czt_scratch_len",
    "czt_spiral",
    "czt_u",
    "dtft_band",
    "dtft_band_u",
    "frft",
    "frft_inverse",
    "frft_u",
    "zoom_fft",
    "zoom_fft_u",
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


class _V64(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double), ("cov", ctypes.c_double)]


class _V32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float), ("cov", ctypes.c_float)]


class _C32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float)]


def _load() -> ctypes.CDLL:
    names = {"win32": "ricemath_czt_capi.dll", "darwin": "libricemath_czt_capi.dylib"}
    name = names.get(sys.platform, "libricemath_czt_capi.so")
    here = Path(__file__).resolve().parent
    for path in (here / "_lib" / name, here / name, here.parents[1] / "target" / "release" / name):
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


def _precision(precision: int | str) -> tuple[Any, Any, str]:
    """Return the complex type, the real type and the symbol suffix."""
    if precision == "ratio":
        return _C64, Ratio, "_ratio"
    if precision == 64:
        return _C64, ctypes.c_double, ""
    if precision == 32:
        return _C32, ctypes.c_float, "_f32"
    return _bad("precision", "must be 32 or 64")


def _real(value: Any, name: str) -> float:
    if isinstance(value, bool) or not (isinstance(value, (int, float)) or _is_float32(value)):
        _bad(name, "must be a real number")
    converted = float(value)
    if isinstance(value, int) and converted != value:
        _bad(name, "integer is not exactly representable as a float")
    return converted



def _scalar(value: Any, name: str, f_type: Any) -> Any:
    """Convert a scalar to its selected C ABI type."""
    return Ratio(value) if f_type is Ratio else f_type(_real(value, name))


def _count(value: int, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        _bad(name, "must be a nonnegative integer")
    if value >= 1 << 64:
        message = "does not fit in size_t"
        msg = "Overflow"
        raise CztOverflowError(msg, name, message)
    return value


def _as_complex(value: Any, name: str) -> complex:
    if isinstance(value, bool) or not (
        isinstance(value, (int, float, complex)) or _is_float32(value)
    ):
        _bad(name, "must contain numbers")
    if isinstance(value, int):
        return complex(_real(value, name))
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


def czt_direct(x: Iterable[complex], start: Real, step: Real, m: int, *,
               precision: int = 64) -> list[complex]:
    """Transform `x` by the defining sum; `start` and `step` are in cycles per sample.

    `m` is the number of output points. `precision` is 64 (`f64`) or 32 (`f32`).

    >>> round(czt_direct(x=[1, 1], start=0.0, step=0.5, m=2)[0].real, 9)
    2.0
    """
    c_type, f_type, suffix = _precision(precision)
    args, _ = _x_args(c_type, x)
    args += [_scalar(start, "start", f_type), _scalar(step, "step", f_type)]
    return _call("czt_direct", suffix, c_type, args, _count(m, "m"), None)


def czt(x: Iterable[complex], start: Real, step: Real, m: int, *,
        precision: int = 64, std_dev: Any = None) -> Any:
    """Transform `x` quickly by Bluestein's method; the same result as `czt_direct`.

    `start` and `step` are in cycles per sample. `m` is the number of output points.
    With `std_dev` the result is `(values, variances)`: see `czt_u`.

    >>> round(czt(x=[1, 1], start=0.0, step=0.5, m=2)[0].real, 9)
    2.0
    """
    if std_dev is not None:
        return czt_u(x, std_dev, start, step, m, precision=precision)
    c_type, f_type, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    args += [_scalar(start, "start", f_type), _scalar(step, "step", f_type)]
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


def band_frequencies(low: Real, high: Real, include_high: bool, m: int, *,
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
    status = fn(_scalar(low, "low", f_type), _scalar(high, "high", f_type),
                ctypes.c_int32(1 if include_high else 0), out, _SIZE_T(size),
                ctypes.byref(detail))
    if status != 0:
        _raise(status, detail)
    return [float(v) for v in out]


def zoom_fft(x: Iterable[float], low: Real, high: Real, rate: Real, include_high: bool,
             m: int, *, precision: int = 64, std_dev: Any = None) -> Any:
    """Transform the real signal `x` in the band from `low` to `high`, in hertz.

    `rate` is the sampling rate in hertz. `m` is the number of output points.
    With `std_dev` the result is `(values, variances)`: see `zoom_fft_u`.

    >>> len(zoom_fft(x=[1.0, 0.0, 0.0, 0.0], low=0.0, high=1.0, rate=4.0, include_high=False, m=3))
    3
    """
    if std_dev is not None:
        return zoom_fft_u(x, std_dev, low, high, rate, include_high, m, precision=precision)
    c_type, f_type, suffix = _precision(precision)
    sample_type = ctypes.c_double if f_type is Ratio else f_type
    values = [_real(v, "x") for v in x]
    args: list[Any] = [
        (sample_type * len(values))(*values), _SIZE_T(len(values)), _scalar(low, "low", f_type),
        _scalar(high, "high", f_type), _scalar(rate, "rate", f_type),
        ctypes.c_int32(1 if include_high else 0),
    ]
    size = _count(m, "m")
    extra = len(values) + _scratch_or_zero(len(values), size)
    return _call("zoom_fft", suffix, c_type, args, size, extra)


def _extra(n: int, m: int) -> int:
    """Return a scratch size in complex items that fits every function with variances."""
    return n + m + _scratch_or_zero(n, m)


def _call_u(name: str, suffix: str, c_type: Any, args: list[Any], m: int,
            scratch: int) -> tuple[list[complex], list[tuple[float, float, float]]]:
    """Call an export with variances; return the values and the variance triples."""
    v_type = _V64 if suffix == "" else _V32
    out = (c_type * m)()
    variance = (v_type * m)()
    detail = _Detail()
    fn = getattr(_LIB, f"rm_czt_{name}{suffix}")
    status = fn(*args, out, _SIZE_T(m), variance, _SIZE_T(m), (c_type * scratch)(),
                _SIZE_T(scratch), ctypes.byref(detail))
    if status != 0:
        _raise(status, detail)
    return ([complex(i.re, i.im) for i in out], [(v.re, v.im, v.cov) for v in variance])


def _sigma_args(c_type: Any, f_type: Any, std_dev: Any, *, real: bool) -> list[Any]:
    """Return the pointer and length of the `std_dev` array.

    One value is for all samples. A complex value holds the deviation of the real part
    and of the imaginary part.
    """
    if isinstance(std_dev, (int, float, complex)) or _is_float32(std_dev):
        items = [std_dev]
    else:
        items = list(std_dev)
    for item in items:
        if isinstance(item, bool) or not (
            isinstance(item, (int, float, complex)) or _is_float32(item)
        ):
            _bad("std_dev", "must contain numbers")
        if real and isinstance(item, complex):
            _bad("std_dev", "must be real for real samples")
    if real:
        return [(f_type * len(items))(*[complex(i).real for i in items]), _SIZE_T(len(items))]
    array = (c_type * len(items))()
    for i, item in enumerate(items):
        c = complex(item)
        array[i].re = c.real
        array[i].im = c.imag if isinstance(item, complex) else c.real
    return [array, _SIZE_T(len(items))]


def czt_u(x: Iterable[complex], std_dev: Any, start: Real, step: Real, m: int, *,
          precision: int = 64) -> tuple[list[complex], list[tuple[float, float, float]]]:
    """Transform `x` as `czt` and give the variance of each output.

    `std_dev` is one value for all samples, or one for each sample. A real value for complex
    samples is used for both parts; a complex value holds the standard uncertainty of the
    real part and of the imaginary part. The errors of the
    samples are independent. Each variance is `(var Re y, var Im y, cov)`; it is exact.
    The values have the same bits as `czt`.

    >>> czt_u(x=[1, 1], std_dev=0.5, start=0.0, step=0.5, m=1)[1]
    [(0.5, 0.5, 0.0)]
    """
    c_type, f_type, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    args += _sigma_args(c_type, f_type, std_dev, real=False)
    args += [_scalar(start, "start", f_type), _scalar(step, "step", f_type)]
    size = _count(m, "m")
    return _call_u("czt_u", suffix, c_type, args, size, _extra(n, size))


def frft(x: Iterable[complex], alpha: Real, *, precision: int = 64,
         std_dev: Any = None) -> Any:
    """Return the fractional Fourier sum of `x`: `sum x[j] exp(-2 pi i j k alpha)`.

    This is the sum of Bailey and Swarztrauber (1991), not the optics transform of the same name.
    `alpha` is in `-1..1`. The output has the length of `x`. With `std_dev` the result is
    `(values, variances)`.

    >>> round(frft(x=[1, 1], alpha=0.5)[0].real, 9)
    2.0
    """
    if std_dev is not None:
        return frft_u(x, std_dev, alpha, precision=precision)
    c_type, f_type, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    args.append(_scalar(alpha, "alpha", f_type))
    return _call("frft", suffix, c_type, args, n, _extra(n, n))


def frft_inverse(x: Iterable[complex], *, precision: int = 64) -> list[complex]:
    """Return the inverse of `frft` at `alpha = 1/n`, with the factor `1/n`.

    >>> [round(v.real, 9) for v in frft_inverse(x=[2, 0])]
    [1.0, 1.0]
    """
    c_type, _, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    return _call("frft_inverse", suffix, c_type, args, n, _extra(n, n))


def frft_u(x: Iterable[complex], std_dev: Any, alpha: Real, *, precision: int = 64
           ) -> tuple[list[complex], list[tuple[float, float, float]]]:
    """Return `frft` and the variance of each output; see `czt_u` for `std_dev`.

    >>> frft_u(x=[1, 1], std_dev=0.5, alpha=0.5)[1][0]
    (0.5, 0.5, 0.0)
    """
    c_type, f_type, suffix = _precision(precision)
    args, n = _x_args(c_type, x)
    args += _sigma_args(c_type, f_type, std_dev, real=False)
    args.append(_scalar(alpha, "alpha", f_type))
    return _call_u("frft_u", suffix, c_type, args, n, _extra(n, n))


def czt_batch(x: Iterable[complex], n: int, start: Real, step: Real, m: int, *,
              precision: int = 64) -> list[complex]:
    """Transform rows of length `n`, one after the other in `x`, with one set of chirp factors.

    Each row gives `m` outputs; the result has `m` outputs for each row, in row order.
    Each row has the same bits as `czt` on that row.

    >>> [round(v.real, 9) + 0.0 for v in czt_batch(x=[1, 1, 1, 1], n=2, start=0.0, step=0.5, m=2)]
    [2.0, 0.0, 2.0, 0.0]
    """
    c_type, f_type, suffix = _precision(precision)
    args, total = _x_args(c_type, x)
    args += [_SIZE_T(_count(n, "n")), _scalar(start, "start", f_type),
             _scalar(step, "step", f_type)]
    rows = total // n if n else 0
    size = rows * _count(m, "m")
    return _call("czt_batch", suffix, c_type, args, size, _extra(n, size))


def _is_real(x: list[Any]) -> bool:
    return all((isinstance(v, (int, float)) or _is_float32(v))
               and not isinstance(v, bool) for v in x)


def dtft_band(x: Iterable[complex], start: Real, step: Real, m: int, *,
              precision: int = 64, std_dev: Any = None) -> Any:
    """Return the spectrum of real or complex samples at `m` frequencies, in cycles per sample.

    The frequencies are `start + k * step`. With `std_dev` the result is `(values, variances)`.

    >>> round(dtft_band(x=[1.0, 1.0], start=0.0, step=0.5, m=2)[0].real, 9)
    2.0
    """
    if std_dev is not None:
        return dtft_band_u(x, std_dev, start, step, m, precision=precision)
    c_type, f_type, suffix = _precision(precision)
    items = list(x)
    size = _count(m, "m")
    scalars = [_scalar(start, "start", f_type), _scalar(step, "step", f_type)]
    if _is_real(items):
        args: list[Any] = [(f_type * len(items))(*[v.real for v in items]),
                           _SIZE_T(len(items)), *scalars]
        return _call("dtft_band_real", suffix, c_type, args, size, _extra(len(items), size))
    args, n = _x_args(c_type, items)
    return _call("dtft_band", suffix, c_type, args + scalars, size, _extra(n, size))


def dtft_band_u(x: Iterable[complex], std_dev: Any, start: Real, step: Real, m: int, *,
                precision: int = 64
                ) -> tuple[list[complex], list[tuple[float, float, float]]]:
    """Return `dtft_band` and the variance of each output; see `czt_u` for `std_dev`.

    >>> dtft_band_u(x=[1.0, 1.0], std_dev=0.5, start=0.0, step=0.5, m=1)[1]
    [(0.5, 0.0, 0.0)]
    """
    c_type, f_type, suffix = _precision(precision)
    items = list(x)
    size = _count(m, "m")
    scalars = [_scalar(start, "start", f_type), _scalar(step, "step", f_type)]
    if _is_real(items):
        args: list[Any] = [(f_type * len(items))(*[v.real for v in items]),
                           _SIZE_T(len(items))]
        args += _sigma_args(c_type, f_type, std_dev, real=True) + scalars
        return _call_u("dtft_band_real_u", suffix, c_type, args, size, _extra(len(items), size))
    args, n = _x_args(c_type, items)
    args += _sigma_args(c_type, f_type, std_dev, real=False) + scalars
    return _call_u("dtft_band_u", suffix, c_type, args, size, _extra(n, size))


def zoom_fft_u(x: Iterable[float], std_dev: Any, low: Real, high: Real, rate: Real,
               include_high: bool, m: int, *, precision: int = 64
               ) -> tuple[list[complex], list[tuple[float, float, float]]]:
    """Return `zoom_fft` and the variance of each output; `std_dev` is real, see `czt_u`.

    >>> len(zoom_fft_u(x=[1.0, 0.0], std_dev=0.1, low=0.0, high=1.0, rate=4.0,
    ...                include_high=False, m=2)[1])
    2
    """
    c_type, f_type, suffix = _precision(precision)
    values = [_real(v, "x") for v in x]
    args: list[Any] = [(f_type * len(values))(*values), _SIZE_T(len(values))]
    args += _sigma_args(c_type, f_type, std_dev, real=True)
    args += [_scalar(low, "low", f_type), _scalar(high, "high", f_type),
             _scalar(rate, "rate", f_type),
             ctypes.c_int32(1 if include_high else 0)]
    size = _count(m, "m")
    return _call_u("zoom_fft_u", suffix, c_type, args, size, _extra(len(values), size))


def amplitude_phase_u(value: complex, variance: tuple[float, float, float], *,
                      precision: int = 64) -> tuple[float, float]:
    """Return the standard uncertainty of the amplitude and of the phase of `value`.

    `variance` is `(var Re, var Im, cov)`. When `value` is zero within its uncertainty
    this raises `CztInvalidInputError` that names `value`.

    >>> tuple(round(v, 9) for v in amplitude_phase_u(10, (0.01, 0.04, 0.0)))
    (0.1, 0.02)
    """
    c_type, f_type, suffix = _precision(precision)
    v_type = _V64 if suffix == "" else _V32
    c = _as_complex(value, "value")
    amplitude = f_type()
    phase = f_type()
    detail = _Detail()
    fn = getattr(_LIB, f"rm_czt_amplitude_phase_u{suffix}")
    status = fn(c_type(c.real, c.imag), v_type(*[float(v) for v in variance]),
                ctypes.byref(amplitude), ctypes.byref(phase), ctypes.byref(detail))
    if status != 0:
        _raise(status, detail)
    return (float(amplitude.value), float(phase.value))


_register(globals())
