"""Check that the examples of docs/pages/examples.md are the program and its output.

Run: cargo run --offline -q --example daily_examples | python3 -I tools/check_examples.py
It reads the Rust output on stdin and compares it with the page.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"
SOURCE = ROOT / "examples/daily_examples.rs"
MIN_EXAMPLES = 3


def programs(text: str) -> list[str]:
    """Return the code between the example markers, one indent level removed."""
    pattern = r"// example:start \d+\n(.*?)// example:end \d+"
    found = re.findall(pattern, text, re.DOTALL)
    return [
        "\n".join(ln.removeprefix("    ") for ln in code.rstrip().split("\n"))
        for code in found
    ]


def blocks(page: str) -> list[tuple[str, str]]:
    """Return each Rust block with its output block."""
    found = re.findall(r"```rust\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
    return [(code.rstrip(), out.rstrip()) for code, out in found]


def faults(page: str, source: str, output: str) -> list[str]:
    """Return the faults of the page against the program and its output."""
    codes = programs(source)
    shown = blocks(page)
    out = []
    if len(shown) < MIN_EXAMPLES:
        out.append(f"fewer than {MIN_EXAMPLES} examples")
    if [code for code, _ in shown] != codes:
        out.append("a Rust block is not the program")
    if "\n".join(text for _, text in shown) != output.rstrip():
        out.append("the output blocks are not the output of the program")
    return out


def main() -> int:
    """Compare the page with the program and print each fault."""
    found = faults(
        PAGE.read_text(encoding="utf-8"),
        SOURCE.read_text(encoding="utf-8"),
        sys.stdin.read(),
    )
    for fault in found:
        sys.stderr.write(f"docs/pages/examples.md: {fault}\n")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
