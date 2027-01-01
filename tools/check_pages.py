"""Check the form of each user page (a page with the user-page mark)."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
NEEDED = (
    "README.md",
    "docs/pages/functions.md",
    "docs/pages/under-construction.md",
    "docs/pages/examples.md",
)
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "blood": ("blood/README.md",),
}
PREP = "<!-- package: in preparation -->"
LANGUAGE_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget(?:\.org)?|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    out += [
        f"{label}: registry absence claim: {m}"
        for m in sorted(set(REGISTRY_ABSENCE.findall(text)))
    ]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    if label == "blood/README.md":
        out += [
            f"{label}: missing: {part}"
            for part in ("pre-alpha", "Blood 0.0.25", "\nNot in this language:")
            if part not in text
        ]
    if label in LANGUAGE_PAGES and PREP not in text and "## Functions" not in text:
        out.append(f"{label}: no function text and no line: {PREP}")
    return out


def self_test() -> None:
    """Check the rule of a page in preparation."""
    base = "# T\n\n**Languages:** x\n\nbody\n\n## Release notes\n\nNo release yet.\n\n---\n"
    base += "justanyone.com LICENSE-MIT LICENSE-APACHE\n" + MARK + "\n"
    page = "kotlin/README.md"
    assert faults(page, base), "a page with no mark and no functions is a fault"
    assert not faults(page, base.replace("body", PREP + "\nbody")), "a page in preparation is ok"
    assert not faults("go/README.md", base), "other pages are not changed"
    bad = base.replace("body", "The package is not on NuGet yet.")
    found = faults("vb/README.md", bad)
    assert "vb/README.md: registry absence claim: not on NuGet" in found, found
    print("check_pages self test: ok")


def main() -> None:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")


def run() -> None:
    """Run the self test or the check."""
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()


if __name__ == "__main__":
    run()
