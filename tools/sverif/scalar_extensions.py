"""Write independent rows for scalar-uncertainty spreadsheet calls."""

import importlib.util
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("fresh", ROOT / "tools/sverif/fresh_points.py")
assert spec is not None and spec.loader is not None
fresh = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fresh)
fresh.OUT = ROOT / "tests/sverif/generated/scalar_extensions.tsv"
# Preserve the defining sums, but supply one equal uncertainty per component.
fresh.draw = lambda: 8
fresh.main()
