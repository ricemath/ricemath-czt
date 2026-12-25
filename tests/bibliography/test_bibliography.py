"""Tests of tools/bibliography.py on a small sample (standard library only, under 1 s each)."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"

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


def run(root: Path, flag: str) -> subprocess.CompletedProcess:
    """Run the tool on a sample root."""
    return subprocess.run(
        [sys.executable, "-I", str(TOOL), flag, "--root", str(root)],
        capture_output=True, text=True, check=False,
    )


class Bibliography(unittest.TestCase):
    """Each failure of the check, and the green case."""

    def sample(self, functions, **kw):
        """Make a sample in a temporary folder and return its path."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        make(root, functions, **kw)
        return root

    def fails(self, root, text):
        """The check fails and its output has `text`."""
        result = run(root, "--check")
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn(text, result.stdout)

    def test_good_sample_passes_and_write_is_stable(self):
        root = self.sample(DEF_ALPHA + DEF_BETA)
        self.assertEqual(run(root, "--check").returncode, 0)
        self.assertIn("# References", (root / "src" / "m.rs").read_text(encoding="utf-8"))

    def test_function_without_entry_fails_and_names_it(self):
        root = self.sample(DEF_ALPHA)
        self.fails(root, "beta: no entry")

    def test_complete_function_in_gap_list_fails(self):
        root = self.sample(DEF_ALPHA + DEF_BETA, gaps="alpha\tno reason\n", first="alpha\n")
        self.fails(root, "alpha: is complete but is in docs/missing-citations.txt")

    def test_gap_not_in_first_gaps_fails(self):
        root = self.sample(DEF_ALPHA, gaps="beta\tnot written\n", first="")
        self.fails(root, "beta: is a gap but not in docs/bibliography/first-gaps.txt")

    def test_gap_in_first_gaps_passes(self):
        root = self.sample(DEF_ALPHA, gaps="beta\tnot written\n", first="beta\n")
        self.assertEqual(run(root, "--check").returncode, 0)

    def test_name_not_in_src_fails(self):
        root = self.sample(DEF_ALPHA + DEF_BETA + '["gamma"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n')
        self.fails(root, "gamma: the function does not exist in src/")

    def test_ref_names_no_work_fails(self):
        bad = DEF_BETA.replace("smith2000", "nobody1999")
        root = self.sample(DEF_ALPHA + bad)
        self.fails(root, "ref names no work")

    def test_via_missing_fails(self):
        bad = DEF_BETA.replace('read = "direct"', 'read = "via"')
        root = self.sample(DEF_ALPHA + bad)
        self.fails(root, "needs `via`")

    def test_heading_missing_fails(self):
        bad = DEF_ALPHA.replace("#alpha", "#nothing")
        root = self.sample(bad + DEF_BETA)
        self.fails(root, "the method is missing")

    def test_direct_ref_without_locator_fails(self):
        bad = DEF_BETA.replace('locator = "p. 3"', 'locator = "missing"')
        root = self.sample(DEF_ALPHA + bad)
        self.fails(root, "needs a locator")

    def test_changed_generated_file_fails(self):
        root = self.sample(DEF_ALPHA + DEF_BETA)
        page = root / "docs" / "pages" / "bibliography.md"
        page.write_text(page.read_text(encoding="utf-8") + "x\n", encoding="utf-8")
        self.fails(root, "bibliography.md: differs from the generated text")

    def test_spec_read_stronger_than_register_fails(self):
        spec = ("name: s\nfunctions:\n  - alpha\ncitations:\n  - source: \"S\"\n    work: smith2000\n"
                "    locator: \"p. 1\"\n    read: direct\n")
        root = self.sample(DEF_ALPHA + DEF_BETA, spec=spec)
        self.fails(root, "more than the register")


if __name__ == "__main__":
    unittest.main()
