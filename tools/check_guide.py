"""Check that the examples of the uncertainty guide are the programs and their output.

Run: cargo run --offline -q --example uncertainty_guide | python3 -I tools/check_guide.py
It reads the Rust output on stdin and compares it with the page.
The Go example checks its own output (go test); here the page is compared with it.
"""

import re
import runpy
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/guide/numbers-with-an-uncertainty.md"


def marked(text: str) -> str:
    """Return the lines between the guide markers, one indent level removed."""
    lines = (
        text.split("// guide:start\n", 1)[1]
        .split("// guide:end", 1)[0]
        .rstrip()
        .split("\n")
    )
    return "\n".join(line.removeprefix("    ").removeprefix("\t") for line in lines)


def blocks(page: str, lang: str) -> list[str]:
    """Return the fenced blocks of one language, each followed by its output block."""
    found = re.findall(
        rf"```{lang}\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL
    )
    return [f"{code.rstrip()}\n@@\n{out.rstrip()}" for code, out in found]


def main() -> int:
    """Compare the page with the programs and print each fault."""
    page = PAGE.read_text(encoding="utf-8")
    faults = []
    output = sys.stdin.read()
    rust = marked((ROOT / "examples/uncertainty_guide.rs").read_text(encoding="utf-8"))
    if blocks(page, "rust") != [f"{rust}\n@@\n{output.rstrip()}"]:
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


def python_example(page: str) -> None:
    """Run the one complete Python block of a task guide, including its assertions."""
    found = re.findall(r"^```python\n(.*?)^```$", page, re.MULTILINE | re.DOTALL)
    if len(found) != 1 or "assert " not in found[0]:
        message = "a task guide needs one Python block with a result assertion"
        raise ValueError(message)
    with tempfile.TemporaryDirectory(prefix="czt-guide-") as folder:
        program = Path(folder) / "example.py"
        program.write_text(found[0], encoding="utf-8")
        runpy.run_path(str(program), run_name="__main__")


def task_guides() -> int:
    """Run every new task guide; keep the separate uncertainty guide check."""
    folder = ROOT / "docs/guide"
    pages = sorted(folder.glob("*.md"))
    tasks = [p for p in pages if p.name not in {"index.md", "numbers-with-an-uncertainty.md"}]
    if not 4 <= len(tasks) <= 8:
        message = "the index needs four to eight task guides"
        raise ValueError(message)
    index = (folder / "index.md").read_text(encoding="utf-8")
    sys.path.insert(0, str(ROOT / "python"))
    try:
        for page in tasks:
            if f"({page.name})" not in index:
                message = f"index does not link to {page.name}"
                raise ValueError(message)
            python_example(page.read_text(encoding="utf-8"))
        if "--task-self-test" in sys.argv:
            page = (folder / "find-a-spectrum.md").read_text(encoding="utf-8")
            try:
                python_example(page.replace('"2.000"', '"9.000"'))
            except AssertionError:
                print("task guide check rejects a wrong Python result")
            else:
                message = "the check accepted a wrong Python result"
                raise AssertionError(message)
    finally:
        sys.path.pop(0)
    print(f"task guide Python examples: ok, {len(tasks)} pages")
    return 0


if __name__ == "__main__":
    sys.exit(task_guides() if {"--tasks", "--task-self-test"} & set(sys.argv) else main())
