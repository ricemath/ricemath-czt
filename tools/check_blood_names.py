"""Compare the public function names of src/ with those of blood/ and the page of Blood.

A public function of src/ must be a public function of blood/czt/ or be named in the
line `Not in this language:` of blood/README.md. A number form with an ending named in
that line is also named. Usage: check_blood_names.py [ROOT] | --self-test
"""

import pathlib
import re
import shutil
import sys
import tempfile

# `_u` is not here: a name such as zoom_fft_u must be named itself.
ENDINGS = ("_ratio", "_i64", "_propagate")


def rust_names(root: pathlib.Path) -> set[str]:
    """Public free functions of src/ (column 0 only)."""
    names: set[str] = set()
    for path in sorted((root / "src").rglob("*.rs")):
        names |= set(re.findall(r"(?m)^pub fn (\w+)", path.read_text(encoding="utf-8")))
    return names


def blood_names(root: pathlib.Path) -> set[str]:
    """Public functions of blood/czt/ (column 0, no test files)."""
    names: set[str] = set()
    for path in sorted((root / "blood" / "czt").glob("*.blood")):
        if not path.name.endswith("_tests.blood"):
            names |= set(re.findall(r"(?m)^pub fn (\w+)", path.read_text(encoding="utf-8")))
    return names


def page_line(root: pathlib.Path) -> str:
    """Return the text of the line `Not in this language:` of the page."""
    text = (root / "blood" / "README.md").read_text(encoding="utf-8")
    match = re.search(r"(?m)^Not in this language:(.*)$", text)
    return match.group(1) if match else ""


def check(root: pathlib.Path) -> list[str]:
    """Return one line for each public name that is in neither place."""
    line = page_line(root)
    named = set(re.findall(r"`(\w+)`", line))
    have = blood_names(root)
    out = []
    for name in sorted(rust_names(root)):
        ending = any(name.endswith(e) and e in named for e in ENDINGS)
        if name not in have and name not in named and not ending:
            out.append(
                f"ERROR: the function {name} of src/ is not in blood/czt/"
                " and not in the line Not in this language:"
            )
    return out


def self_test(root: pathlib.Path) -> None:
    """Check that a name in neither place is found by name, in a copy of the files."""
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp)
        shutil.copytree(root / "src", copy / "src")
        shutil.copytree(root / "blood", copy / "blood", ignore=shutil.ignore_patterns(".blood"))
        assert not check(copy), check(copy)
        page = copy / "blood" / "README.md"
        text = page.read_text(encoding="utf-8").replace("`zoom_fft_u`", "`x`")
        page.write_text(text, encoding="utf-8")
        found = check(copy)
        assert any("function zoom_fft_u " in f for f in found), found
        (copy / "src" / "extra.rs").write_text("pub fn brand_new_name() {}\n", encoding="utf-8")
        assert any("brand_new_name" in f for f in check(copy))
    print("check_blood_names self-test: ok")


if __name__ == "__main__":
    base = pathlib.Path(__file__).resolve().parent.parent
    if sys.argv[1:] == ["--self-test"]:
        self_test(base)
        sys.exit(0)
    problems = check(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else base)
    print("\n".join(problems) if problems else "blood names: ok")
    sys.exit(1 if problems else 0)
