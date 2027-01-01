"""Write independent rows for scalar-uncertainty spreadsheet calls."""

import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "fresh", ROOT / "tools/sverif/fresh_points.py"
)
if spec is None or spec.loader is None:
    sys.exit("cannot load the independent generator")
fresh = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fresh)
out = ROOT / "tests/sverif/generated/scalar_extensions.tsv"
with fresh.mp.workdps(50):
    fresh.variance_rows(
        ("czt_u", "frft_u", "dtft_band_u", "dtft_band_real_u", "zoom_fft_u"),
        scalar=True,
    )
    fresh.additional_rows()
lines = [
    "# generator: tools/sverif/scalar_extensions.py mpmath 50 digits",
    "function\targs\toracle\tupstream\tscale",
    *("\t".join(row) for row in fresh.ROWS if row[0].endswith("_u")),
]
data = ("\n".join(lines) + "\n").encode()
if "--check" in sys.argv:
    if out.read_bytes() != data:
        sys.exit("scalar extensions: byte replay FAILED")
    print("scalar extensions: byte replay PASS")
else:
    out.write_bytes(data)
