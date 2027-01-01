"""Shared scalar dispatch for generated Python number forms."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, Any, NoReturn, SupportsFloat

if TYPE_CHECKING:
    from collections.abc import Callable

Real = float | int | Fraction | SupportsFloat


class Ratio(ctypes.Structure):
    """The C ABI pair of signed 64-bit integers."""

    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]

    def __init__(self, value: int | Fraction) -> None:
        """Keep an exact pair; reject overflow before ctypes can wrap it."""
        pair = Fraction(value)
        if not all(-(1 << 63) <= v < (1 << 63) for v in (pair.numerator, pair.denominator)):
            message = "ratio numerator and denominator must fit signed 64-bit integers"
            raise OverflowError(message)
        super().__init__(pair.numerator, pair.denominator)


def is_float32(value: Any) -> bool:
    """Recognize an already loaded NumPy scalar without importing NumPy."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked(value: Any, name: str, namespace: dict[str, Any]) -> float:
    bad: Callable[[str, str], NoReturn] = namespace["_bad"]
    if isinstance(value, bool):
        bad(name, "bool is not a real argument")
    try:
        result = float(value)
    except (OverflowError, ValueError, TypeError):
        bad(name, "must fit a real number")
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        bad(name, "integer is not exactly representable as a float")
    return result


def _dispatch(function: Any, forms: tuple[str, str, str],
              namespace: dict[str, Any]) -> Any:
    signature = inspect.signature(function)
    scalars = [name for name, p in signature.parameters.items()
               if p.annotation in ("float", "Real")]

    @wraps(function)
    def call(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[name] for name in scalars]
        precision = bound.arguments.get("precision", 64)
        if precision not in (32, 64):
            namespace["_bad"]("precision", "must be 32 or 64")
        namespace["_precision"](precision)
        if values and all(is_float32(value) for value in values):
            precision = 32
        has_ratio = (forms[1] != "-"
                     and not function.__name__.endswith("_u")
                     and bound.arguments.get("std_dev") is None)
        ratio = (has_ratio and bool(values)
                 and all(isinstance(value, (int, Fraction)) for value in values)
                 )
        for name, value in zip(scalars, values, strict=True):
            if not isinstance(value, (int, float, Fraction)) and not is_float32(value):
                namespace["_bad"](name, "must be a real number")
            converted = _checked(value, name, namespace)
            if precision == 32 and math.isfinite(converted) and not math.isfinite(
                ctypes.c_float(converted).value,
            ):
                namespace["_bad"](name, "value exceeds the f32 range")
            if isinstance(value, Fraction) and not has_ratio:
                namespace["_bad"](name, "this function has no ratio form")
            bound.arguments[name] = value if ratio else converted
        bound.arguments["precision"] = "ratio" if ratio else precision
        return function(*bound.args, **bound.kwargs)

    call.__annotations__ = dict(function.__annotations__)
    for name in scalars:
        call.__annotations__[name] = Real
    return call


def install(namespace: dict[str, Any], forms: dict[str, tuple[str, str, str]],
            generated: dict[str, Any], calls: dict[str, Any]) -> None:
    """Install generated registrations and the existing uncertainty variants."""
    for name, available in forms.items():
        if available[0] == "-":
            continue
        for variant in (name, name + "_u"):
            if variant in namespace:
                calls[variant] = _dispatch(namespace[variant], available, namespace)
                generated[variant].__module__ = namespace["__name__"]
                namespace[variant] = generated[variant]
