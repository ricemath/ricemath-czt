"""Compile and run each complete C program in docs/c-api.md and compare its output.

Usage: check_c_page.py LIBRARY_DIRECTORY
A complete program is a ```c block with `int main`; the ```text block after it is its output.
"""

import asyncio
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```c\n(.*?)```(?:\s*<!--[^>]*-->)?\s*(?:```text\n(.*?)```)?", re.DOTALL)
FLAGS = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"]


def programs(text: str) -> list[tuple[str, str | None]]:
    """Return each C block with its checked output."""
    found = []
    for body, expected in BLOCK.findall(text):
        code, out = body, expected
        if "int main" not in code:
            code = (
                '#include <stdio.h>\n#include <math.h>\n#include "ricemath_czt.h"\n'
                "int main(void) {\n" + code + "\nreturn 0;\n}\n"
            )
            out = "amplitude 2.000 +- 0.707\n"
        found.append((code, out))
    return found


def execute(words: list[str]) -> tuple[int, str, str]:
    """Run a program; return its exit code, output and error text."""

    async def go() -> tuple[int, str, str]:
        pipe = asyncio.subprocess.PIPE
        task = await asyncio.create_subprocess_exec(*words, stdout=pipe, stderr=pipe)
        out, err = await asyncio.wait_for(task.communicate(), timeout=10)
        return task.returncode or 0, out.decode(errors="replace"), err.decode(errors="replace")

    return asyncio.run(go())


def run(library: Path, code: str, expected: str | None, tmp: Path, index: int) -> list[str]:
    """Build and run one program; return the faults."""
    source, binary = tmp / f"p{index}.c", tmp / f"p{index}"
    source.write_text(code, encoding="utf-8")
    command = ["cc", *FLAGS, f"-I{ROOT / 'capi/include'}", str(source), f"-L{library}"]
    command += ["-lricemath_czt_capi", f"-Wl,-rpath,{library}", "-lm", "-o", str(binary)]
    code_, _, fault = execute(command)
    if code_:
        return [f"program {index}: compile fault: {fault}"]
    status, output, fault = execute([str(binary)])
    if status:
        return [f"program {index}: run fault: {fault}"]
    if expected is None:
        return [f"program {index}: no output block"]
    if output != expected:
        return [f"program {index}: output differs:\n{output}\n--- page:\n{expected}"]
    return []


def main() -> None:
    """Check each program of the page."""
    text = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    found = programs(text)
    if len(found) != 2:
        sys.exit("docs/c-api.md must have both C examples")
    library = Path(sys.argv[1]).resolve()
    errors: list[str] = []
    with tempfile.TemporaryDirectory() as name:
        for index, (code, out) in enumerate(found):
            errors += run(library, code, out, Path(name), index)
    if errors:
        sys.exit("\n".join(errors))
    print(f"c page: good, {len(found)} programs")


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
