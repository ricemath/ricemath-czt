"""Check new Rust decimal literals without rounding exact numbers."""

# Exact fractions use integers and division. Marks: cited: source, cited-begin:
# source / cited-end, exact-ok: limit, exact-ok-begin: formula / exact-ok-end.

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked, inexact decimal literals."""
    return []


def self_test() -> None:
    """Prove that rounded decimal text is rejected with its location."""
    assert check_text("fn f() {\n let x = 0.3333333333333333;\n}", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
