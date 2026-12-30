"""Check that the examples of docs/guide/numbers-with-an-uncertainty.md are the programs, with their output.

Run from anywhere: python3 -I tools/check_guide.py. It runs the Rust example and compares its output
with the page. The Go example checks its own output (go test); here the page is compared with it.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/guide/numbers-with-an-uncertainty.md"


def marked(text: str) -> str:
    """Return the lines between the guide markers, one indent level removed."""
    body = text.split("// guide:start\n", 1)[1].split("// guide:end", 1)[0].rstrip()
    lines = body.rstrip("\n").split("\n")
    return "\n".join(
        line[4:] if line.startswith("    ") else line[1:] if line.startswith("\t") else line
        for line in lines
    )


def blocks(page: str, lang: str) -> list[str]:
    """Return the fenced blocks of one language, each followed by its output block."""
    found = re.findall(rf"```{lang}\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.S)
    return [f"{code.rstrip()}\n@@\n{out.rstrip()}" for code, out in found]


def main() -> int:
    """Compare the page with the programs and print each fault."""
    page = PAGE.read_text(encoding="utf-8")
    faults = []
    run = subprocess.run(
        ["cargo", "run", "--offline", "-q", "--example", "uncertainty_guide"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    rust = marked((ROOT / "examples/uncertainty_guide.rs").read_text(encoding="utf-8"))
    if blocks(page, "rust") != [f"{rust}\n@@\n{run.stdout.rstrip()}"]:
        faults.append("the Rust block or its output is not the example")
    go_src = (ROOT / "go/example_guide_test.go").read_text(encoding="utf-8")
    go_out = "\n".join(
        line.removeprefix("\t// ").rstrip()
        for line in go_src.split("// Output:\n", 1)[1].split("\n}")[0].split("\n")
    )
    if blocks(page, "go") != [f"{marked(go_src)}\n@@\n{go_out.strip()}"]:
        faults.append("the Go block or its output is not the example")
    for fault in faults:
        sys.stderr.write(f"docs/guide/numbers-with-an-uncertainty.md: {fault}\n")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
