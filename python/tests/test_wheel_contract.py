"""Wheel contract: the wheel holds one C library in _lib and loads it with no other library."""

from __future__ import annotations

import asyncio
import importlib.util
import os
import shutil
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
__all__ = ["PackageData", "WheelBuild"]
SUFFIXES = (".so", ".dylib", ".dll")


def _built_library() -> Path | None:
    for name in ("libricemath_czt_capi.so", "libricemath_czt_capi.dylib", "ricemath_czt_capi.dll"):
        path = ROOT / "target" / "release" / name
        if path.is_file():
            return path
    return None


def _run(args: list[str], cwd: Path, env: dict[str, str]) -> int:
    """Run Python with `args` in `cwd` and return the exit status."""
    async def go() -> int:
        proc = await asyncio.create_subprocess_exec(sys.executable, *args, cwd=cwd, env=env)
        return await proc.wait()

    return asyncio.run(go())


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
        for tool in ("pip", "setuptools", "wheel"):
            if importlib.util.find_spec(tool) is None:
                self.skipTest(f"build tool missing: {tool}")
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "python"
            ignore = shutil.ignore_patterns("*.so", "*.dylib", "*.dll", "__pycache__")
            shutil.copytree(PYTHON, work, ignore=ignore)
            lib_dir = work / "pyrmathczt" / "_lib"
            lib_dir.mkdir()
            shutil.copy2(library, lib_dir / library.name)
            out = Path(tmp) / "dist"
            command = [
                "-I", "-m", "pip", "wheel", "--no-deps",
                "--no-build-isolation", "--no-index", "-w", str(out), str(work),
            ]
            self.assertEqual(_run(command, Path(tmp), os.environ.copy()), 0)
            wheels = list(out.glob("*.whl"))
            self.assertEqual(len(wheels), 1)
            empty = Path(tmp) / "empty"
            empty.mkdir()
            with zipfile.ZipFile(wheels[0]) as archive:
                libs = [n for n in archive.namelist() if n.endswith(SUFFIXES)]
                self.assertEqual(libs, [f"pyrmathczt/_lib/{library.name}"])
                for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                    matches = [name for name in archive.namelist() if name.endswith(filename)]
                    self.assertTrue(matches, filename)
                    self.assertEqual(archive.read(matches[0]), (ROOT / filename).read_bytes())
                archive.extractall(empty)
            code = "import pyrmathczt; assert pyrmathczt.czt_scratch_len(5, 4) is not None"
            status = _run(["-c", code], empty, {"PYTHONPATH": str(empty)})
            self.assertEqual(status, 0)


if __name__ == "__main__":
    unittest.main()
