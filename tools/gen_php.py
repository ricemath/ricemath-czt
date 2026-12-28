"""Make php/src/declarations.h from the C header of the library."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_czt.h"
TARGET = ROOT / "php" / "src" / "declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_czt.h. Do not edit. */\n"
TYPEDEF = re.compile(r"typedef struct (\w+) \{.*?\} (\w+);", re.DOTALL)
FUNCTION = re.compile(r"^\w[\w ]*?\s+\**rm_czt_\w+\(.*?\);", re.DOTALL | re.MULTILINE)


def declarations(text: str) -> str:
    """Return the type and function declarations of a header text, each type once."""
    body = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln for ln in body.splitlines() if not ln.lstrip().startswith("#")]
    body = "\n".join(lines)
    seen: set[str] = set()
    parts: list[str] = []
    for found in TYPEDEF.finditer(body):
        if found.group(2) not in seen:
            seen.add(found.group(2))
            parts.append(found.group(0))
    parts.extend(found.group(0) for found in FUNCTION.finditer(body))
    return NOTE + "\n\n".join(parts) + "\n"


def main() -> int:
    """Write the file, or with --check compare it. Return the exit code."""
    want = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in sys.argv:
        have = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if have != want:
            message = "php/src/declarations.h is out of date: run python3 tools/gen_php.py"
            sys.stderr.write(message + "\n")
            return 1
        return 0
    TARGET.write_text(want, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
