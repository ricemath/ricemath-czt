"""Write the language line, the footer and the mark of each user page.

Run `python3 -I tools/gen_pages.py` to write the pages, and with `--check` to
compare them without a write. The check of the form is tools/check_pages.py.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-czt/blob/main/"
MARK = "<!-- user-page -->"

# (name, page, folder or None, anchor). A page of None means the page is chosen by the folder.
LANGUAGES = (
    ("Rust", "README.md", ".", "rust"),
    ("Go", "go/README.md", "go", "go"),
    ("Python", "python/README.md", "python", "python"),
    ("JavaScript and TypeScript", "wasm/js/README.md", "wasm", "js"),
    ("C", "docs/c-api.md", "capi", "c"),
    ("R", "r/README.md", "r", "r"),
    ("Perl", "docs/perl.md", "perl", "perl"),
    ("Java", "java/README.md", "java", "java"),
    ("Ada", "docs/ada.md", "ada", "ada"),
    ("Kotlin", "kotlin/README.md", "kotlin", "kotlin"),
    ("Fortran", "fortran/README.md", "fortran", "fortran"),
    ("COBOL", "cobol/README.md", "cobol", "cobol"),
    ("MATLAB and Octave", "docs/matlab.md", "matlab", "matlab"),
    ("C# and .NET", "csharp/README.md", "csharp", "csharp"),
    ("Excel", "docs/excel.md", "excel", "excel"),
    ("PHP", "php/README.md", "php", "php"),
    ("Swift", "swift/README.md", "swift", "swift"),
    ("Visual Basic", "vb/README.md", "vb", "vb"),
)
OTHER_PAGES = ("docs/pages/functions.md", "docs/pages/under-construction.md", "docs/excel-xll.md")

WHAT = {
    "Kotlin": (
        "The Kotlin package will call the C library from the Java virtual machine",
        "Use the [Java package](java/README.md) now, because Kotlin calls Java code",
    ),
    "PHP": (
        "The PHP package will call the C library through the foreign function interface of PHP",
        "Use the [C library](docs/c-api.md) or the [Python package](python/README.md) now",
    ),
    "Swift": (
        "The Swift package will call the C library from Swift code",
        "Use the [C library](docs/c-api.md) now, because Swift can import a C header",
    ),
    "Visual Basic": (
        "The Visual Basic package will use the .NET assembly of the library",
        "Use the [C# and .NET package](csharp/README.md) now, because Visual Basic runs on .NET",
    ),
}

FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), "
    "at your option.\n\n"
    f"{MARK}\n"
)

RELEASE_NOTES = (
    "## Release notes\n\n"
    f"- 0.1.0: first release. See the [changelog]({B}CHANGELOG.md) for the list of changes.\n"
)


def exists(folder: str) -> bool:
    """Tell if the folder of a language exists."""
    return (ROOT / folder).is_dir()


def language_line() -> str:
    """Return the one-line list of the languages."""
    items = []
    for name, page, folder, anchor in LANGUAGES:
        if exists(folder):
            items.append(f"[{name}]({B}{page})")
        else:
            link = f"{B}docs/pages/under-construction.md#{anchor}"
            items.append(f"[{name} (under construction)]({link})")
    return "**Languages:** " + " | ".join(items)


def under_construction() -> str:
    """Return the text of the page of the languages with no folder."""
    out = [
        "# Under construction",
        "",
        language_line(),
        "",
        "These languages have no package yet.",
        "",
    ]
    for name, _page, folder, anchor in LANGUAGES:
        if exists(folder):
            continue
        what, now = WHAT[name]
        text = f"Under construction. {what}. {now}."
        out += [f'<a id="{anchor}"></a>', "", f"## {name}", "", text, ""]
    return "\n".join(out) + "\n" + FOOTER


def strip_footer(text: str) -> str:
    """Remove the mark and the old footer from the end of a page."""
    text = text.replace(MARK + "\n", "").replace(MARK, "").rstrip() + "\n"
    cut = text.rfind("\n---\n")
    if cut >= 0 and "justanyone.com" in text[cut:] and "\n## " not in text[cut:]:
        text = text[:cut].rstrip() + "\n"
    return text


def normal(text: str) -> str:
    """Return the page with its language line, release notes and footer."""
    lines = [ln for ln in strip_footer(text).split("\n") if not ln.startswith("**Languages:**")]
    title = next(i for i, ln in enumerate(lines) if ln.startswith("# "))
    rest = lines[title + 1 :]
    while rest and not rest[0].strip():
        rest.pop(0)
    body = "\n".join([*lines[: title + 1], "", language_line(), "", *rest]).rstrip() + "\n"
    if "\n## Release notes" not in body:
        body += "\n" + RELEASE_NOTES
    return body + "\n" + FOOTER


def pages() -> dict[str, str]:
    """Return the new text of each page, by name."""
    out = {}
    for name in [page for _n, page, folder, _a in LANGUAGES if exists(folder)] + list(OTHER_PAGES):
        path = ROOT / name
        if name == "docs/pages/under-construction.md":
            out[name] = under_construction()
        elif path.is_file():
            out[name] = normal(path.read_text(encoding="utf-8"))
    return out


def main() -> None:
    """Write the pages, or compare them with --check."""
    new = pages()
    stale = []
    for name, text in new.items():
        path = ROOT / name
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            stale.append(name)
            if "--check" not in sys.argv:
                path.write_text(text, encoding="utf-8")
    if stale and "--check" in sys.argv:
        sys.exit("stale pages, run tools/gen_pages.py: " + ", ".join(stale))


main()
