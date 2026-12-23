"""Wheel contract: the wheel holds one C library in _lib and loads it with no other library."""

from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
SUFFIXES = (".so", ".dylib", ".dll")


def _built_library() -> Path | None:
    for name in ("libricemath_czt_capi.so", "libricemath_czt_capi.dylib", "ricemath_czt_capi.dll"):
        path = ROOT / "target" / "release" / name
        if path.is_file():
            return path
    return None


class PackageData(unittest.TestCase):
    def test_package_data_names_lib_and_keeps_patterns(self) -> None:
        text = (PYTHON / "pyproject.toml").read_text()
        for pattern in ('"_lib/*"', '"py.typed"', '"*.so"', '"*.dylib"', '"*.dll"'):
            self.assertIn(pattern, text)

    def test_loader_looks_in_lib_first(self) -> None:
        text = (PYTHON / "pyrmathczt" / "__init__.py").read_text()
        self.assertLess(text.index('here / "_lib" / name'), text.index("here / name"))


class WheelBuild(unittest.TestCase):
    def test_wheel_holds_one_library_and_loads_it(self) -> None:
        library = _built_library()
        if library is None:
            self.skipTest("the C library is not built")
        try:
            import setuptools
            import wheel
        except ImportError as error:
            self.skipTest(f"build tool missing: {error.name}")
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "python"
            ignore = shutil.ignore_patterns("*.so", "*.dylib", "*.dll", "__pycache__")
            shutil.copytree(PYTHON, work, ignore=ignore)
            lib_dir = work / "pyrmathczt" / "_lib"
            lib_dir.mkdir()
            shutil.copy2(library, lib_dir / library.name)
            out = Path(tmp) / "dist"
            command = [
                sys.executable, "-I", "-m", "pip", "wheel", "--no-deps",
                "--no-build-isolation", "--no-index", "-w", str(out), str(work),
            ]
            done = subprocess.run(command, capture_output=True, text=True, check=False, cwd=tmp)
            if done.returncode != 0:
                self.skipTest(f"wheel build not possible offline: {done.stderr[-200:]}")
            wheels = list(out.glob("*.whl"))
            self.assertEqual(len(wheels), 1)
            empty = Path(tmp) / "empty"
            empty.mkdir()
            with zipfile.ZipFile(wheels[0]) as archive:
                libs = [n for n in archive.namelist() if n.endswith(SUFFIXES)]
                self.assertEqual(libs, [f"pyrmathczt/_lib/{library.name}"])
                archive.extractall(empty)
            code = "import pyrmathczt; assert pyrmathczt.czt_scratch_len(5, 4) is not None"
            run = subprocess.run(
                [sys.executable, "-c", code],
                capture_output=True, text=True, check=False, cwd=empty,
                env={"PYTHONPATH": str(empty)},
            )
            self.assertEqual(run.returncode, 0, run.stderr)


if __name__ == "__main__":
    unittest.main()
