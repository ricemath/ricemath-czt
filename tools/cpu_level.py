"""Print the highest x86-64 level of this processor: x86-64, x86-64-v3 or x86-64-v4.

Linux reads /proc/cpuinfo. Windows asks IsProcessorFeaturePresent. Other systems print x86-64.
"""

import ctypes
import os
import sys
from pathlib import Path

V3 = {"avx2", "bmi1", "bmi2", "fma", "movbe", "f16c"}
V4 = {"avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"}


def level_from_flags(flags: set[str]) -> str:
    """Return the level name for a set of CPU flag names."""
    if not flags.issuperset(V3) or not flags & {"lzcnt", "abm"}:
        return "x86-64"
    return "x86-64-v4" if flags.issuperset(V4) else "x86-64-v3"


def linux_flags() -> set[str]:
    """Read the flag names from /proc/cpuinfo."""
    with Path("/proc/cpuinfo").open(encoding="ascii") as handle:
        for line in handle:
            if line.startswith("flags"):
                return set(line.split(":", 1)[1].split())
    return set()


def windows_level() -> str:
    """Ask Windows for AVX2 and AVX-512 (feature numbers 40 and 41)."""
    loader = "windll"  # this attribute exists on Windows only
    present = getattr(ctypes, loader).kernel32.IsProcessorFeaturePresent
    if not present(40):
        return "x86-64"
    return "x86-64-v4" if present(41) else "x86-64-v3"


def main() -> int:
    """Print the level."""
    if sys.platform.startswith("linux"):
        print(level_from_flags(linux_flags()))
    elif os.name == "nt":
        print(windows_level())
    else:
        print("x86-64")
    return 0


if __name__ == "__main__":
    sys.exit(main())
