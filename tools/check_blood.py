"""Check the native Blood package offline in a disposable copy."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Keep compiler stores and generated binaries outside the source tree."""
    if shutil.which("blood") is None:
        raise SystemExit("Blood 0.0.25 is required")
    env = dict(os.environ, BLOOD_TOOLCHAIN_AUTO="0", BLOOD_OFFLINE="1")
    with tempfile.TemporaryDirectory(prefix="czt-blood-") as folder:
        work = Path(folder) / "work"
        shutil.copytree(ROOT / "blood", work, ignore=shutil.ignore_patterns(".blood"))
        for args in (
            ["--version"],
            ["check"],
            ["test", "--slowest", "20"],
            ["lint"],
            ["build", "check.main", "-o", str(Path(folder) / "check-main")],
        ):
            subprocess.run(
                ["bash", "-c", 'ulimit -v 8388608; exec nice -n 10 blood "$@"', "blood", *args],
                cwd=work,
                env=env,
                check=True,
            )
        subprocess.run([str(Path(folder) / "check-main")], cwd=work, env=env, check=True)
    print("Blood native package: ok")


if __name__ == "__main__":
    main()
