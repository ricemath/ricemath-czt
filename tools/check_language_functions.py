#!/usr/bin/env python3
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
import subprocess
import sys
import tempfile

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

# Source folders per language: (folder, source extensions, skipped folder names).
SKIP_DIRS = {"tests", "test", "t", "examples", "example", "package-tests", "target",
             "node_modules", "generated_tests", "docs", "man"}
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


def norm(text):
    return text.lower().replace("_", "")


def header_names(root):
    """Names of the functions in the headers, prefix removed."""
    names = []
    hdir = os.path.join(root, HEADER_DIR)
    if os.path.isdir(hdir):
        for fn in sorted(os.listdir(hdir)):
            if fn.endswith(".h"):
                with open(os.path.join(hdir, fn), encoding="utf-8") as fh:
                    for m in re.finditer(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", fh.read()):
                        if m.group(1) not in names:
                            names.append(m.group(1))
    if not names:
        raise SystemExit("ERROR: no function name found in " + HEADER_DIR)
    return names


def split_name(name):
    """(base, is_f32, has_uncertainty) of a header name."""
    f32 = name.endswith("_f32")
    if f32:
        name = name[:-4]
    unc = name.endswith("_u")
    if unc:
        name = name[:-2]
    return name, f32, unc


def candidates(name):
    base, f32, unc = split_name(name)
    bases = {norm(base)}
    if base.startswith("czt_") and base != "czt_batch":
        bases.add(norm(base[4:]))
    if base.endswith("_batch"):
        bases.add(norm(base[:-6]) + "batch")
    out = set()
    for b in bases:
        for u in (UNCERTAINTY_WORDS if unc else ("",)):
            for pre in ("", "u") if False else ("",):
                out.add(b + u + pre)
            if unc:
                out.add(b + "u")
        for e in ("",) + EXTRA_WORDS:
            if not unc:
                out.add(b + e)
    if f32:
        out = {c + w for c in out for w in F32_WORDS}
    return out


def tokens_of(path):
    toks = set()
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
    except OSError:
        return toks
    for m in IDENT.finditer(text):
        t = m.group(0)
        toks.add(norm(t))
        if t.lower().startswith(PREFIX):
            toks.add(norm(t[len(PREFIX):]))
    return toks


def language_tokens(root, lang):
    exts = LANGUAGES[lang]
    toks = set()
    base = os.path.join(root, lang)
    for dp, dns, fns in os.walk(base):
        dns[:] = [d for d in dns if d not in SKIP_DIRS]
        for fn in fns:
            ext = os.path.splitext(fn)[1]
            if ext not in exts:
                continue
            if ext == ".md" and lang != "cobol":
                continue
            low = fn.lower()
            if low.endswith("_test.go") or low.endswith("test.java") or low.startswith("test_") \
                    or ".test." in low:
                continue
            toks |= tokens_of(os.path.join(dp, fn))
    return toks


def parse_exceptions(root):
    """Rows of the exception table: (language, function, reason)."""
    path = os.path.join(root, COVERAGE_DOC)
    rows = []
    if not os.path.isfile(path):
        return rows
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            if not line.startswith("|"):
                continue
            cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
            if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
                continue
            rows.append((cells[0], cells[1], " | ".join(cells[2:])))
    return rows


def run_check(root):
    errors = []
    names = header_names(root)
    callable_names = [n for n in names if n not in NOT_CALLED]
    rows = parse_exceptions(root)
    used = set()
    for lang, fn, reason in rows:
        if lang not in LANGUAGES:
            errors.append("%s: exception for unknown language (function %s)" % (lang, fn))
        if any(b in reason.lower() for b in BAD_REASONS):
            errors.append("%s: exception for %s has no real reason: %s" % (lang, fn, reason))
    lines = []
    for lang in LANGUAGES:
        toks = language_tokens(root, lang)
        count = 0
        f32_marker = any(t.endswith("f32") or t.endswith("float32") for t in toks)
        for n in callable_names:
            present = bool(candidates(n) & toks)
            if not present and n.endswith("_f32") and f32_marker and (candidates(n[:-4]) & toks):
                present = True  # the 32-bit form is chosen by a suffix or a precision argument
            excs = [r for r in rows if r[0] == lang and (r[1] == n or (r[1] == "*_f32" and n.endswith("_f32")))]
            for r in excs:
                used.add(r)
            if present:
                count += 1
                for r in excs:
                    errors.append("%s: exception for %s is not necessary: the function is there" % (lang, r[1]))
            elif not excs:
                errors.append("%s: function %s is absent" % (lang, n))
        lines.append("%s: %d of %d functions" % (lang, count, len(callable_names)))
    for r in rows:
        if r not in used and r[0] in LANGUAGES and not any(
                x for x in errors if x.startswith(r[0] + ": exception for " + r[1])):
            errors.append("%s: exception for %s is not necessary: no such function" % (r[0], r[1]))
    return lines, sorted(set(errors))


def self_test(root):
    """Copy one folder, remove one function, expect the check to name it."""
    with tempfile.TemporaryDirectory() as tmp:
        for part in (HEADER_DIR, "docs/language-coverage.md") + tuple(LANGUAGES):
            src = os.path.join(root, part)
            dst = os.path.join(tmp, part)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            if os.path.isdir(src):
                shutil.copytree(src, dst, ignore=shutil.ignore_patterns("target", "node_modules"))
            elif os.path.isfile(src):
                shutil.copy(src, dst)
        _, base_errors = run_check(tmp)
        if base_errors:
            print("SELF-TEST FAILED: the copy is not clean: " + base_errors[0])
            return 1
        target = "czt_batch"
        lang = "go"
        cands = candidates(target)

        def scrub(match):
            t = match.group(0)
            low = norm(t[len(PREFIX):] if t.lower().startswith(PREFIX) else t)
            return "removed_name" if low in cands else t

        for dp, _, fns in os.walk(os.path.join(tmp, lang)):
            for fn in fns:
                if fn.endswith(".go") and not fn.endswith("_test.go"):
                    p = os.path.join(dp, fn)
                    with open(p, encoding="utf-8") as fh:
                        text = fh.read()
                    new = IDENT.sub(scrub, text)
                    if new != text:
                        with open(p, "w", encoding="utf-8") as fh:
                            fh.write(new)
        _, errs = run_check(tmp)
        want = "%s: function %s is absent" % (lang, target)
        if want not in errs:
            print("SELF-TEST FAILED: the check did not name " + want)
            return 1
    print("SELF-TEST OK: the check names a removed function")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test(a.root)
    lines, errors = run_check(a.root)
    for l in lines:
        print(l)
    for e in errors:
        print("ERROR " + e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
