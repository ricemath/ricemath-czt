"""Check new Rust decimal literals without rounding exact numbers."""

# Exact fractions use integers and division. Marks: cited: source, cited-begin:
# source / cited-end, exact-ok: limit, exact-ok-begin: formula / exact-ok-end.

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)"
    r'|(?P<raw>\b(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<word>[a-zA-Z_][a-zA-Z_0-9]*)|(?P<other>.)",
    re.DOTALL,
)
NUMBER = re.compile(
    r"(?<![\w])(?:0[xob][a-zA-Z_0-9]+|"
    r"[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z][a-zA-Z_0-9]*)?)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            position += 2
        else:
            position += 1
    return position


def code_lines(text: str) -> list[tuple[str, str]]:
    """Mask literals and comments, retaining line positions and line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    position = 0
    line = 0
    while position < len(text):
        token = LEXEME.match(text, position)
        assert token is not None
        end = block_end(text, position) if token.lastgroup == "block" else token.end()
        value = text[position:end]
        if token.lastgroup == "comment":
            comments[line] = value[2:].strip()
        if token.lastgroup not in {"word", "other"}:
            masked[position:end] = ["\n" if char == "\n" else " " for char in value]
        line += value.count("\n")
        position = end
    return [
        (code, comments.get(index, "")) for index, code in enumerate("".join(masked).splitlines())
    ]


def exact_literal(literal: str) -> bool:
    """Test a decimal value as a rational, with no binary float conversion."""
    value = literal.removesuffix("f64").removesuffix("f32").replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimals(code: str) -> list[str]:
    """Find decimal tokens, excluding radix integers, fields, ranges and methods."""
    found = []
    for token in NUMBER.finditer(code):
        literal = token.group()
        before = code[: token.start()].rstrip()
        field = before.endswith(".") and not before.endswith("..")
        if (
            field
            or literal.startswith(("0x", "0o", "0b"))
            or re.search(r"[iu](?:8|16|32|64|128|size)$", literal)
        ):
            continue
        if "." in literal or "e" in literal.lower() or literal.endswith(("f32", "f64")):
            found.append(literal)
    return found


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Apply a line mark and return exemption and missing-reason flags."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    mark = MARK.fullmatch(comment)
    if mark is None:
        return bool(active), False
    kind, begin, reason = mark.groups()
    if not reason.strip():
        return bool(active), True
    if begin:
        active.add(kind)
    return True, False


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked, inexact decimal literals."""
    errors = []
    active: set[str] = set()
    for line, (code, comment) in enumerate(code_lines(text), 1):
        if code.strip() == "#[cfg(test)]":
            break
        exempt, empty = line_mark(comment, active)
        if empty:
            errors.append(f"{path}:{line}: mark requires text after the colon")
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in decimals(code)
            if not exempt and not exact_literal(literal)
        )
    return errors


def self_test() -> None:
    """Check every required passing and failing form in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 1usize; 2isize; 3i128; 4u64",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        '/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; b'x'; '\\n'; '\\u{30}'; b\"0.1\"; br##\"0.1\"##",
        'r#"line\n0.1"#; /* line\n0.2 */ 1.0',
        'let s = "\\"0.1"; 1.0;',
        'r##"0.1 "# 0.2"##; 0xdead_beef_u64; 0xff_f32',
        "// cited: source\n1.0",
    )
    failures = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n// exact-ok-end\n0.1",
        "1..0.1",
        '"// cited: x"; 0.1',
        "/* // cited: x */ 0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "// cited: source\n0.1",
        "/* first\n/* nested */\n*/ 0.1",
    )
    for text in passes:
        assert not check_text(text, "case.rs"), text
    for text in failures:
        assert check_text(text, "case.rs"), text
    assert check_text("fn f() {\n let x = 0.3333333333333333;\n}", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each listed file and report missing paths as errors."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the in-memory tests or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
