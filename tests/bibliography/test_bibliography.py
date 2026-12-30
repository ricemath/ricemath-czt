"""Tests of tools/bibliography.py on a small sample (standard library only, under 1 s each)."""

import contextlib
import importlib.util
import io
import tempfile
from pathlib import Path

TOOL_PATH = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
_SPEC = importlib.util.spec_from_file_location("bibliography_tool", TOOL_PATH)
assert _SPEC is not None
assert _SPEC.loader is not None
TOOL = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(TOOL)

SRC = """/// Add one.
///
/// # Examples
/// ```
/// ```
pub fn alpha(x: u8) -> u8 {
    x
}

/// Beta.
pub fn beta() {}
"""
WORKS = """[smith2000]
kind = "paper"
authors = ["Smith, A."]
title = "A paper"
year = 2000
checked = "no"
"""
DEF_ALPHA = """["alpha"]
kind = "definition"
method = "docs/methods/m.md#alpha"
"""
DEF_BETA = """["beta"]
kind = "published"
method = "docs/methods/m.md#beta"
refs = [{ work = "smith2000", locator = "p. 3", read = "direct", role = "formula" }]
"""
METHODS = "# M\n\n## alpha\n\nDefinition: x.\n\n## beta\n\nText.\n"


def make(root: Path, functions: str, gaps: str = "", first: str = "", spec: str = "") -> None:
    """Write a sample repository and its generated files."""
    (root / "src").mkdir()
    (root / "src" / "m.rs").write_text(SRC, encoding="utf-8")
    bib = root / "docs" / "bibliography"
    bib.mkdir(parents=True)
    (root / "docs" / "methods").mkdir()
    (root / "docs" / "methods" / "m.md").write_text(METHODS, encoding="utf-8")
    (bib / "works.toml").write_text(WORKS, encoding="utf-8")
    (bib / "functions.toml").write_text(functions, encoding="utf-8")
    (bib / "first-gaps.txt").write_text(first, encoding="utf-8")
    (root / "docs" / "missing-citations.txt").write_text(gaps, encoding="utf-8")
    if spec:
        (root / "spec").mkdir()
        (root / "spec" / "s.yaml").write_text(spec, encoding="utf-8")
    run(root, "--write")


class Result:
    """The exit code and the output of one run."""

    def __init__(self, returncode: int, stdout: str) -> None:
        """Keep the two values."""
        self.returncode = returncode
        self.stdout = stdout


def run(root: Path, flag: str) -> Result:
    """Run the tool in this process on a sample root."""
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        code = TOOL.main([flag, "--root", str(root)])
    return Result(code, buffer.getvalue())


def sample(functions: str, **kw: str) -> Path:
    """Make a sample in a new temporary folder and return its path."""
    root = Path(tempfile.mkdtemp(prefix="bib-test-"))
    make(root, functions, **kw)
    return root


def fails(root: Path, text: str) -> None:
    """Assert that the check fails and its output has `text`."""
    result = run(root, "--check")
    assert result.returncode == 1, result.stdout
    assert text in result.stdout, result.stdout


def test_good_sample_passes_and_write_is_stable() -> None:
    """Given a good sample, the check passes and the rustdoc has a References part."""
    root = sample(DEF_ALPHA + DEF_BETA)
    assert run(root, "--check").returncode == 0
    assert "# References" in (root / "src" / "m.rs").read_text(encoding="utf-8")


def test_function_without_entry_fails_and_names_it() -> None:
    """Given a function with no entry, the check names it."""
    fails(sample(DEF_ALPHA), "beta: no entry")


def test_complete_function_in_gap_list_fails() -> None:
    """Given a complete function in the gap list, the check fails."""
    root = sample(DEF_ALPHA + DEF_BETA, gaps="alpha\tno reason\n", first="alpha\n")
    fails(root, "alpha: is complete but is in docs/missing-citations.txt")


def test_gap_not_in_first_gaps_fails() -> None:
    """Given a gap name that is not in first-gaps.txt, the check fails."""
    root = sample(DEF_ALPHA, gaps="beta\tnot written\n", first="")
    fails(root, "beta: is a gap but not in docs/bibliography/first-gaps.txt")


def test_gap_in_first_gaps_passes() -> None:
    """Given a gap name in first-gaps.txt, the check passes."""
    root = sample(DEF_ALPHA, gaps="beta\tnot written\n", first="beta\n")
    assert run(root, "--check").returncode == 0


def test_name_not_in_src_fails() -> None:
    """Given an entry for a name that is not in src/, the check fails."""
    extra = '["gamma"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
    fails(sample(DEF_ALPHA + DEF_BETA + extra), "gamma: the function does not exist in src/")


def test_ref_names_no_work_fails() -> None:
    """Given a ref to a work that is not in works.toml, the check fails."""
    fails(sample(DEF_ALPHA + DEF_BETA.replace("smith2000", "nobody1999")), "ref names no work")


def test_via_missing_fails() -> None:
    """Given a via ref with no `via` key, the check fails."""
    bad = DEF_BETA.replace('read = "direct"', 'read = "via"')
    fails(sample(DEF_ALPHA + bad), "needs `via`")


def test_heading_missing_fails() -> None:
    """Given a method heading that does not exist, the check fails."""
    fails(sample(DEF_ALPHA.replace("#alpha", "#nothing") + DEF_BETA), "the method is missing")


def test_direct_ref_without_locator_fails() -> None:
    """Given a direct ref with no locator, the check fails."""
    bad = DEF_BETA.replace('locator = "p. 3"', 'locator = "missing"')
    fails(sample(DEF_ALPHA + bad), "needs a locator")


def test_changed_generated_file_fails() -> None:
    """Given a changed file of the doc comments, the check fails; the files not in git are written again."""
    root = sample(DEF_ALPHA + DEF_BETA)
    page = root / "docs" / "pages" / "bibliography.md"
    page.write_text(page.read_text(encoding="utf-8") + "x\n", encoding="utf-8")
    assert run(root, "--check").returncode == 0
    assert not page.read_text(encoding="utf-8").endswith("x\n")
    source = root / "src" / "m.rs"
    text = source.read_text(encoding="utf-8").replace("p. 3", "p. 4")
    source.write_text(text, encoding="utf-8")
    fails(root, "m.rs: differs from the generated text")


def test_spec_read_stronger_than_register_fails() -> None:
    """Given a spec that says direct for a work the register has as none, the check fails."""
    spec = (
        'name: s\nfunctions:\n  - alpha\ncitations:\n  - source: "S"\n    work: smith2000\n'
        '    locator: "p. 1"\n    read: direct\n'
    )
    fails(sample(DEF_ALPHA + DEF_BETA, spec=spec), "more than the register")


if __name__ == "__main__":
    for name, fn in sorted(globals().items()):
        if name.startswith("test_"):
            fn()
    print("bibliography tests ok")
