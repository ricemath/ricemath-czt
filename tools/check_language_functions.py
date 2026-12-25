"""Check that each language folder has each function of the C header.

Standard library only. Usage:
    tools/check_language_functions.py [--root DIR] [--self-test]
Exit 0 when each language has each function or an exception with a real reason.
Exit 1 otherwise; the message names the language and the function.
"""

import argparse
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

PREFIX = "rm_czt_"
HEADER_DIR = "capi/include"
COVERAGE_DOC = "docs/language-coverage.md"

# One table of the rules.
# Functions that a user does not call: status text, work length.
NOT_CALLED = ("czt_scratch_len", "status_message")
# Endings of a header name and the words that other languages use for them.
UNCERTAINTY_WORDS = ("u", "withuncertainty", "uncertainty", "propagate", "with", "unc")
F32_WORDS = ("f32", "float32", "single", "f")
EXTRA_WORDS = ("detail",)
# Words that an exception reason may not be.
BAD_REASONS = ("not written yet", "todo", "tbd", "later", "missing", "not done")

# Source folders per language: (source extensions).
SKIP_DIRS = {
    "tests",
    "test",
    "t",
    "examples",
    "example",
    "package-tests",
    "target",
    "node_modules",
    "generated_tests",
    "docs",
    "man",
}
LANGUAGES = {
    "go": (".go",),
    "python": (".py", ".pyi"),
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "r": (".R", ".r", ".c"),
    "perl": (".pm", ".pl"),
    "java": (".java",),
    "csharp": (".cs",),
    "ada": (".ads", ".adb"),
    "fortran": (".f90",),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs"),
    "excel-xll": (".c", ".h"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),  # README counts for cobol only
}
IDENT = re.compile(r"[A-Za-z0-9_]+")


def norm(text: str) -> str:
    """Lower-case a name and drop the underscores."""
    return text.lower().replace("_", "")


def header_names(root: str | Path) -> list[str]:
    """Names of the functions in the headers, prefix removed."""
    names: list[str] = []
    hdir = Path(root) / HEADER_DIR
    if hdir.is_dir():
        for path in sorted(hdir.glob("*.h")):
            text = path.read_text(encoding="utf-8")
            for m in re.finditer(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", text):
                if m.group(1) not in names:
                    names.append(m.group(1))
    if not names:
        message = "ERROR: no function name found in " + HEADER_DIR
        raise SystemExit(message)
    return names


def split_name(name: str) -> tuple[str, bool, bool]:
    """Return (base, is_f32, has_uncertainty) of a header name."""
    f32 = name.endswith("_f32")
    if f32:
        name = name[:-4]
    unc = name.endswith("_u")
    if unc:
        name = name[:-2]
    return name, f32, unc


def candidates(name: str) -> set[str]:
    """Return the spellings that another language may use for a header name."""
    base, f32, unc = split_name(name)
    bases = {norm(base)}
    if base.startswith("czt_") and base != "czt_batch":
        bases.add(norm(base[4:]))
    if base.endswith("_batch"):
        bases.add(norm(base[:-6]) + "batch")
    out: set[str] = set()
    for b in bases:
        if unc:
            out.update(b + u for u in UNCERTAINTY_WORDS)
        else:
            out.update(b + e for e in ("", *EXTRA_WORDS))
    if f32:
        out = {c + w for c in out for w in F32_WORDS}
    return out


def tokens_of(path: str | Path) -> set[str]:
    """Return the normalised identifiers of one source file."""
    toks: set[str] = set()
    try:
        text = Path(path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return toks
    for m in IDENT.finditer(text):
        t = m.group(0)
        toks.add(norm(t))
        if t.lower().startswith(PREFIX):
            toks.add(norm(t[len(PREFIX) :]))
    return toks


def language_tokens(root: str | Path, lang: str) -> set[str]:
    """Return the identifiers of the source files of one language folder."""
    exts = LANGUAGES[lang]
    toks: set[str] = set()
    for dp, dns, fns in os.walk(Path(root) / lang):
        dns[:] = [d for d in dns if d not in SKIP_DIRS]
        for fn in fns:
            ext = Path(fn).suffix
            if ext not in exts or (ext == ".md" and lang != "cobol"):
                continue
            low = fn.lower()
            is_test = low.endswith(("_test.go", "test.java"))
            if is_test or low.startswith("test_") or ".test." in low:
                continue
            toks |= tokens_of(Path(dp) / fn)
    return toks


def parse_exceptions(root: str | Path) -> list[tuple[str, str, str]]:
    """Rows of the exception table: (language, function, reason)."""
    path = Path(root) / COVERAGE_DOC
    rows: list[tuple[str, str, str]] = []
    if not path.is_file():
        return rows
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        rows.append((cells[0], cells[1], " | ".join(cells[2:])))
    return rows


def check_rows(rows: list[tuple[str, str, str]]) -> list[str]:
    """Return the errors of the exception table itself."""
    errors = []
    for lang, fn, reason in rows:
        if lang not in LANGUAGES:
            errors.append(f"{lang}: exception for unknown language (function {fn})")
        if any(b in reason.lower() for b in BAD_REASONS):
            errors.append(f"{lang}: exception for {fn} has no real reason: {reason}")
    return errors


def check_language(
    root: str | Path,
    lang: str,
    callable_names: list[str],
    rows: list[tuple[str, str, str]],
    used: set[tuple[str, str, str]],
) -> tuple[int, list[str]]:
    """Return (count, errors) of one language."""
    errors: list[str] = []
    toks = language_tokens(root, lang)
    count = 0
    f32_marker = any(t.endswith(("f32", "float32")) for t in toks)
    for n in callable_names:
        present = bool(candidates(n) & toks)
        if not present and n.endswith("_f32") and f32_marker and (candidates(n[:-4]) & toks):
            present = True  # the 32-bit form is chosen by a suffix or a precision argument
        excs = [
            r
            for r in rows
            if r[0] == lang and (r[1] == n or (r[1] == "*_f32" and n.endswith("_f32")))
        ]
        used.update(excs)
        if present:
            count += 1
            errors += [
                f"{lang}: exception for {r[1]} is not necessary: the function is there"
                for r in excs
            ]
        elif not excs:
            errors.append(f"{lang}: function {n} is absent")
    return count, errors


def run_check(root: str | Path) -> tuple[list[str], list[str]]:
    """Run the whole check; return (report lines, sorted errors)."""
    callable_names = [n for n in header_names(root) if n not in NOT_CALLED]
    rows = parse_exceptions(root)
    errors = check_rows(rows)
    used: set[tuple[str, str, str]] = set()
    lines = []
    for lang in LANGUAGES:
        count, errs = check_language(root, lang, callable_names, rows, used)
        errors += errs
        lines.append(f"{lang}: {count} of {len(callable_names)} functions")
    for r in rows:
        prefix = f"{r[0]}: exception for {r[1]}"
        if r not in used and r[0] in LANGUAGES and not any(x.startswith(prefix) for x in errors):
            errors.append(f"{prefix} is not necessary: no such function")
    return lines, sorted(set(errors))


def copy_tree(root: str | Path, tmp: str | Path) -> None:
    """Copy the headers, the table and the language folders to tmp."""
    for part in (HEADER_DIR, COVERAGE_DOC, *LANGUAGES):
        src = Path(root) / part
        dst = Path(tmp) / part
        dst.parent.mkdir(parents=True, exist_ok=True)
        if src.is_dir():
            shutil.copytree(src, dst, ignore=shutil.ignore_patterns("target", "node_modules"))
        elif src.is_file():
            shutil.copy(src, dst)


def remove_function(tmp: str | Path, lang: str, target: str) -> None:
    """Rename every use of one function in the Go source of the copy."""
    cands = candidates(target)

    def scrub(match: re.Match[str]) -> str:
        t = match.group(0)
        low = norm(t[len(PREFIX) :] if t.lower().startswith(PREFIX) else t)
        return "removed_name" if low in cands else t

    for p in Path(tmp, lang).rglob("*.go"):
        if not p.name.endswith("_test.go"):
            text = p.read_text(encoding="utf-8")
            new = IDENT.sub(scrub, text)
            if new != text:
                p.write_text(new, encoding="utf-8")


def self_test(root: str | Path) -> int:
    """Copy one folder, remove one function, expect the check to name it."""
    with tempfile.TemporaryDirectory() as tmp:
        copy_tree(root, tmp)
        _, base_errors = run_check(tmp)
        if base_errors:
            print("SELF-TEST FAILED: the copy is not clean: " + base_errors[0])
            return 1
        lang, target = "go", "czt_batch"
        remove_function(tmp, lang, target)
        _, errs = run_check(tmp)
        want = f"{lang}: function {target} is absent"
        if want not in errs:
            print("SELF-TEST FAILED: the check did not name " + want)
            return 1
    print("SELF-TEST OK: the check names a removed function")
    return 0


def main() -> int:
    """Run the check or the self-test."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test(a.root)
    lines, errors = run_check(a.root)
    for line in lines:
        print(line)
    for e in errors:
        print("ERROR " + e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
