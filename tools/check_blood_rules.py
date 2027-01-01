#!/usr/bin/env python3
"""Check the native Blood rules of blood/ (standard library only).

Usage: check_blood_rules.py [ROOT]   ROOT holds blood/ and Cargo.toml (default: the repository).
       check_blood_rules.py --self-test
Each failure names its file. The exit status is 1 when any rule fails.
"""
import pathlib
import re
import shutil
import sys
import tempfile

WORKSPACE = 'Workspace { members: ["czt", "check"], toolchain: "0.0.25" }'
LIBRARY = 'Package { name: "ricemath_czt", version: "0.1.0", caps: [] }'
MATH = (
    "exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 "
    "sinh cosh tanh cbrt hypot erf erfc"
).split()
CALL = re.compile(r"\b(?:std\.[\w.]*\.|\.)(" + "|".join(MATH) + r")\b\s*\(")
QUALIFIED = re.compile(r"\bstd\.(?:math|num|f64|f32)\.(" + "|".join(MATH) + r")\b")


def code(text):
    """Text without // comments (line and doc comments)."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def squash(text):
    return re.sub(r"\s+", " ", code(text)).strip()


def check(root):
    root = pathlib.Path(root)
    blood = root / "blood"
    problems = []

    def bad(path, why):
        problems.append(f"{path.relative_to(root)}: {why}")

    workspace = blood / "workspace.blood"
    if not workspace.is_file() or squash(workspace.read_text()) != WORKSPACE:
        bad(workspace, "must be exactly " + WORKSPACE)
    library = blood / "czt" / "package.blood"
    text = library.read_text() if library.is_file() else ""
    if squash(text).replace(",}", " }").replace(", }", " }") != LIBRARY.replace(", caps", ", caps"):
        bad(library, "must be exactly " + LIBRARY)
    for word in ("deps", "test_deps"):
        if re.search(r"\b" + word + r"\b", code(text)):
            bad(library, f"the library has no {word}")
    cargo = (root / "Cargo.toml").read_text()
    match = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M)
    want = re.search(r'version:\s*"([^"]+)"', text)
    if not match or not want or match.group(1) != want.group(1):
        bad(library, "version differs from Cargo.toml")
    for package in sorted(blood.glob("*/package.blood")):
        if re.search(r"\bffi\b", code(package.read_text())):
            bad(package, "ffi is not allowed")
    for source in sorted(blood.rglob("*.blood")):
        if ".blood" in source.relative_to(blood).parts[:-1]:
            continue
        body = code(source.read_text())
        if re.search(r"\bextern\b", body):
            bad(source, "extern is not allowed")
        in_library = source.is_relative_to(blood / "czt")
        if in_library and source.name != "package.blood":
            if not source.name.endswith("_tests.blood") and "std.sys." in body:
                bad(source, "std.sys. is not allowed in library code")
            if CALL.search(body) or QUALIFIED.search(body):
                bad(source, "a standard library math function is not allowed")
    bugs = blood / "COMPILER-BUGS.md"
    lines = bugs.read_text().splitlines() if bugs.is_file() else []
    if not lines or not lines[0].startswith("# "):
        bad(bugs, "needs a title on the first line")
    if "<!-- user-page -->" in "\n".join(lines):
        bad(bugs, "must not carry the user-page mark")
    return problems


def self_test():
    source = pathlib.Path(__file__).resolve().parent.parent
    if check(source):
        print("\n".join(check(source)))
        return 1
    mutations = [
        ("blood/czt/package.blood", 'caps: []', 'caps: [.Fs]'),
        ("blood/czt/package.blood", '"0.1.0"', '"0.2.0"'),
        ("blood/czt/package.blood", 'caps: [] }', 'caps: [], deps: [] }'),
        ("blood/check/package.blood", 'caps:', 'ffi: [], caps:'),
        ("blood/workspace.blood", ', toolchain: "0.0.25"', ""),
        ("blood/czt/complex.blood", "namespace ricemath_czt", "namespace ricemath_czt\nextern fn f()"),
        ("blood/check/main.blood", "namespace check", "namespace check\nextern fn f()"),
        ("blood/czt/complex.blood", "namespace ricemath_czt", "namespace ricemath_czt\nlet a = std.sys.Fs"),
        ("blood/czt/complex.blood", "namespace ricemath_czt", "namespace ricemath_czt\nlet a = x.sin()"),
        ("blood/czt/complex.blood", "namespace ricemath_czt", "namespace ricemath_czt\nlet a = std.math.hypot(1.0, 2.0)"),
    ]
    for name, old, new in mutations:
        with tempfile.TemporaryDirectory() as tmp:
            copy = pathlib.Path(tmp) / "copy"
            shutil.copytree(source / "blood", copy / "blood", ignore=shutil.ignore_patterns(".blood"))
            shutil.copy(source / "Cargo.toml", copy / "Cargo.toml")
            path = copy / name
            path.write_text(path.read_text().replace(old, new, 1))
            found = check(copy)
            if not any(line.startswith(name) for line in found):
                print(f"self-test: change in {name} was accepted: {new!r}")
                return 1
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "copy"
        shutil.copytree(source / "blood", copy / "blood", ignore=shutil.ignore_patterns(".blood"))
        shutil.copy(source / "Cargo.toml", copy / "Cargo.toml")
        path = copy / "blood/czt/complex.blood"
        path.write_text(path.read_text() + "// extern std.sys.Fs sin( x.sin()\n")
        if check(copy):
            print("self-test: a comment was rejected")
            return 1
    print("check_blood_rules self-test: ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    problems = check(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent)
    print("\n".join(problems) if problems else "blood rules: ok")
    sys.exit(1 if problems else 0)
