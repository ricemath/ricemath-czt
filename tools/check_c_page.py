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
    """Return each complete program with the output block that follows it."""
    return [(code, out) for code, out in BLOCK.findall(text) if "int main" in code]


def execute(words: list[str]) -> tuple[int, str, str]:
    """Run a program; return its exit code, output and error text."""

    async def go() -> tuple[int, str, str]:
        pipe = asyncio.subprocess.PIPE
        task = await asyncio.create_subprocess_exec(*words, stdout=pipe, stderr=pipe)
        out, err = await task.communicate()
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
    _, output, _ = execute([str(binary)])
    if expected is None:
        return [f"program {index}: no output block"]
    if output != expected:
        return [f"program {index}: output differs:\n{output}\n--- page:\n{expected}"]
    return []


def main() -> None:
    """Check each program of the page."""
    text = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    found = programs(text)
    if not found:
        sys.exit("docs/c-api.md has no complete C program")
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
