"""Compile and run each C block in docs/c-api.md and compare its output.

Usage: check_c_page.py LIBRARY_DIRECTORY
Complete programs use the following output block. Fragments use explicit result checks.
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
        if "rm_czt_czt_direct_ratio" in code:
            code = number_form_checks(code)
            out = "number forms: ok\n"
        elif "int main" not in code:
            code = (
                '#include <stdio.h>\n#include <math.h>\n#include "ricemath_czt.h"\n'
                "int main(void) {\n" + code + "\nreturn 0;\n}\n"
            )
            out = "amplitude 2.000 +- 0.707\n"
        found.append((code, out))
    return found


def number_form_checks(body: str) -> str:
    """Check the outputs stated in the comments of the generated number example."""
    lines = []
    for line in body.splitlines():
        if not line.startswith("rm_czt_") or ");" not in line:
            lines.append(line)
            continue
        call = line.split(";", 1)[0]
        buffer = "outf" if "_f32(" in call else "out"
        last = "2.0" if "_i64(" in call else "0.0"
        epsilon = "FLT_EPSILON" if "_f32(" in call else "DBL_EPSILON"
        lines.append(f"if (({call}) != RM_CZT_STATUS_OK) return 1;")
        lines.append(f"if ({buffer}[0].re != 2.0 || {buffer}[0].im != 0.0) return 2;")
        lines.append(f"if (fabs({buffer}[1].re - {last}) > 8 * {epsilon}) return 3;")
        lines.append(f"if (fabs({buffer}[1].im) > 8 * {epsilon}) return 4;")
    return (
        "#include <stdio.h>\n#include <math.h>\n#include <float.h>\n"
        '#include "ricemath_czt.h"\nint main(void) {\n'
        + "\n".join(lines)
        + '\nputs("number forms: ok");\nreturn 0;\n}\n'
    )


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
        return [f"program {index}: run fault (exit {status}): {fault}"]
    if expected is None:
        return [f"program {index}: no output block"]
    if output != expected:
        return [f"program {index}: output differs:\n{output}\n--- page:\n{expected}"]
    return []


def main() -> None:
    """Check each program of the page."""
    text = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    found = programs(text)
    if len(found) != 3:
        sys.exit("docs/c-api.md must have all three C examples")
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
