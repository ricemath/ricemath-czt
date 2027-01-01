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

WORKSPACE = 'Workspace { members: ["czt", "check", "example", "bench"], toolchain: "0.0.25" }'
LIBRARY = 'Package { name: "ricemath_czt", version: "0.1.0", caps: [] }'
BENCH = (
    'Package { name: "bench", entry: "bench.main", '
    'deps: [Dep { name: "ricemath_czt" }], caps: [] }'
)
MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
CALL = re.compile(r"(?:\bstd\.[\w.]*\.|\.)(" + "|".join(MATH) + r")\b\s*\(")
QUALIFIED = re.compile(r"\bstd\.(?:math|num|f64|f32)\.(" + "|".join(MATH) + r")\b")


def code(text: str) -> str:
    """Text without // comments (line and doc comments)."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def squash(text: str) -> str:
    """Code text with one space for each run of white space."""
    return re.sub(r"\s+", " ", code(text)).strip()


def _library(root: pathlib.Path, blood: pathlib.Path) -> list[str]:
    """Rules of the workspace file and of the library package file."""
    problems = []
    workspace = blood / "workspace.blood"
    if not workspace.is_file() or squash(workspace.read_text()) != WORKSPACE:
        problems.append(f"{workspace.relative_to(root)}: must be exactly {WORKSPACE}")
    library = blood / "czt" / "package.blood"
    text = library.read_text() if library.is_file() else ""
    name = str(library.relative_to(root))
    if squash(text).replace(", }", " }") != LIBRARY:
        problems.append(f"{name}: must be exactly {LIBRARY}")
    problems += [
        f"{name}: the library has no {word}"
        for word in ("deps", "test_deps")
        if re.search(r"\b" + word + r"\b", code(text))
    ]
    match = re.search(r'^version\s*=\s*"([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE)
    want = re.search(r'version:\s*"([^"]+)"', text)
    if not match or not want or match.group(1) != want.group(1):
        problems.append(f"{name}: version differs from Cargo.toml")
    return problems


def _bench(root: pathlib.Path, blood: pathlib.Path) -> list[str]:
    """The benchmark package is unpublished, has no capability and no foreign interface."""
    package = blood / "bench" / "package.blood"
    name = str(package.relative_to(root))
    text = squash(package.read_text()) if package.is_file() else ""
    if text.replace(", }", " }").replace(",}", " }") != BENCH:
        return [f"{name}: must be exactly {BENCH}"]
    return []


def _source(root: pathlib.Path, blood: pathlib.Path, source: pathlib.Path) -> list[str]:
    """Rules of one Blood source file."""
    name = str(source.relative_to(root))
    body = code(source.read_text())
    problems = []
    if source.name == "package.blood" and re.search(r"\bffi\b", body):
        problems.append(f"{name}: ffi is not allowed")
    if re.search(r"\bextern\b", body):
        problems.append(f"{name}: extern is not allowed")
    in_library = source.is_relative_to(blood / "czt") and source.name != "package.blood"
    if in_library and not source.name.endswith("_tests.blood") and "std.sys." in body:
        problems.append(f"{name}: std.sys. is not allowed in library code")
    if in_library and (CALL.search(body) or QUALIFIED.search(body)):
        problems.append(f"{name}: a standard library math function is not allowed")
    return problems


def _replay_coverage(root: pathlib.Path, blood: pathlib.Path) -> list[str]:
    """Every public transform has a replay name, or a module-head omission."""
    checker = blood / "check" / "main.blood"
    text = checker.read_text() if checker.is_file() else ""
    names = re.search(r"priv fn names\(\).*?\{(.*?)\}", text, re.DOTALL)
    registered = set(re.findall(r'"([^"]+)"', names[1])) if names else set()
    problems = []
    for module in ("direct", "fast", "uncertainty"):
        source = blood / "czt" / f"{module}.blood"
        if not source.is_file():
            problems.append(f"blood/czt/{module}.blood: missing transform module")
            continue
        body = source.read_text()
        public = set(re.findall(r"(?m)^pub fn (\w+)\(", code(body)))
        rust = root / "src" / f"{module}.rs"
        required = set()
        if rust.is_file():
            for name, generic in re.findall(r"pub fn (\w+)(<[^>]+>)?\(", rust.read_text()):
                required.add(name)
                if generic:
                    required.add(f"{name}_f32")
        head = body.split("namespace", 1)[0]
        omitted = set(re.findall(r"(?m)^// Not ported: (\w+): \S.+$", head))
        for name in sorted(public | required):
            if name in omitted and name not in public:
                continue
            if name not in public or name not in registered:
                problems.append(
                    f"blood/czt/{module}.blood: {name} needs a function and replay name "
                    "or a module-head Not ported reason"
                )
    return problems


def check(root: pathlib.Path | str) -> list[str]:
    """Return one line for each broken rule, each naming its file."""
    root = pathlib.Path(root)
    blood = root / "blood"
    problems = _library(root, blood)
    problems += _bench(root, blood)
    problems += _replay_coverage(root, blood)
    for source in sorted(blood.rglob("*.blood")):
        if ".blood" not in source.relative_to(blood).parts[:-1]:
            problems += _source(root, blood, source)
    bugs = blood / "COMPILER-BUGS.md"
    text = bugs.read_text() if bugs.is_file() else ""
    if not text.startswith("# "):
        problems.append(f"{bugs.relative_to(root)}: needs a title on the first line")
    if "<!-- user-page -->" in text:
        problems.append(f"{bugs.relative_to(root)}: must not carry the user-page mark")
    return problems


def self_test() -> int:
    """Run each rule on isolated copies with one change."""
    source = pathlib.Path(__file__).resolve().parent.parent
    if check(source):
        print("\n".join(check(source)))
        return 1
    mutations = [
        (
            "blood/czt/direct.blood",
            "namespace ricemath_czt",
            "namespace ricemath_czt\npub fn missing_replay_case() { }",
        ),
        ("blood/czt/package.blood", "caps: []", "caps: [.Fs]"),
        ("blood/czt/package.blood", '"0.1.0"', '"0.2.0"'),
        ("blood/czt/package.blood", "caps: [] }", "caps: [], deps: [] }"),
        ("blood/check/package.blood", "caps:", "ffi: [], caps:"),
        ("blood/czt/package.blood", "caps: [] }", "caps: [], test_deps: [] }"),
        ("blood/czt/package.blood", "caps: [] }", "caps: [], ffi: [] }"),
        ("blood/workspace.blood", ', toolchain: "0.0.25"', ""),
        (
            "blood/czt/complex.blood",
            "namespace ricemath_czt",
            "namespace ricemath_czt\nextern fn f()",
        ),
        ("blood/check/main.blood", "namespace check", "namespace check\nextern fn f()"),
        ("blood/bench/main.blood", "namespace bench", "namespace bench\nextern fn f()"),
        ("blood/bench/package.blood", "caps: []", "caps: [.Fs]"),
        ("blood/bench/package.blood", "caps: []", "caps: [], ffi: []"),
        ("blood/bench/package.blood", "    deps: [Dep { name: \"ricemath_czt\" }],\n", ""),
        (
            "blood/czt/complex.blood",
            "namespace ricemath_czt",
            "namespace ricemath_czt\nlet a = std.sys.Fs",
        ),
        (
            "blood/czt/complex.blood",
            "namespace ricemath_czt",
            "namespace ricemath_czt\nlet a = x.sin()",
        ),
        (
            "blood/czt/complex.blood",
            "namespace ricemath_czt",
            "namespace ricemath_czt\nlet a = std.math.hypot(1.0, 2.0)",
        ),
    ]
    mutations += [
        (
            "blood/czt/complex.blood",
            "namespace ricemath_czt",
            f"namespace ricemath_czt\nlet a = (x).{function}()",
        )
        for function in MATH
    ]
    for name, old, new in mutations:
        with tempfile.TemporaryDirectory() as tmp:
            copy = pathlib.Path(tmp) / "copy"
            shutil.copytree(
                source / "blood", copy / "blood", ignore=shutil.ignore_patterns(".blood")
            )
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
    problems = check(
        sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parent.parent
    )
    print("\n".join(problems) if problems else "blood rules: ok")
    sys.exit(1 if problems else 0)
