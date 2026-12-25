"""Source and method register of the public functions (standard library only).

Run as `python3 -I tools/bibliography.py --check` or `--write`.
`--write` makes docs/bibliography/works.bib, docs/pages/bibliography.md, the `# References` part of
each rustdoc, a Sources line for each function in docs/pages/functions.md and one README line.
`--check` fails, with the name and what to write, when the register is not true or not complete.
The root can be set with `--root DIR` (the tests use it on a small sample).
"""

import re
import sys
import tomllib
from pathlib import Path

KINDS = ("published", "textbook", "derived", "definition", "algorithm", "constants", "same-as")
READS = ("direct", "via", "none")
ROLES = ("formula", "algorithm", "constants", "range", "see-also")
WORK_KINDS = ("paper", "book", "standard", "report", "dataset", "web", "code")
RANK = {"none": 0, "via": 1, "direct": 2}
PUB_FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?fn\s+([A-Za-z_]\w*)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+([A-Za-z_]\w*)")
PUB_TYPE = re.compile(r"^pub\s+(?:struct|enum|trait)\s+([A-Za-z_]\w*)", re.MULTILINE)
README_MARK = "<!-- bibliography-line -->"
SOURCES_MARK = "**Sources:**"
GAP_DONE = "only a paid standard; closed by the owner's decision of 2026-12-25"


def slug(heading: str) -> str:
    """Return the anchor of a heading, in the style of GitHub."""
    text = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return text.replace(" ", "-")


def load(root: Path) -> dict:
    """Read the register files."""
    bib = root / "docs" / "bibliography"
    data = {"works": {}, "functions": {}, "gaps": {}, "first": []}
    if (bib / "works.toml").is_file():
        data["works"] = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
    if (bib / "functions.toml").is_file():
        data["functions"] = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
    gaps = root / "docs" / "missing-citations.txt"
    if gaps.is_file():
        for line in gaps.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                data["gaps"][name.strip()] = reason.strip()
    first = bib / "first-gaps.txt"
    if first.is_file():
        data["first"] = [
            x.strip() for x in first.read_text(encoding="utf-8").splitlines() if x.strip()
        ]
    return data


def public_names(root: Path) -> dict[str, tuple[Path, int]]:
    """Every public function of src/: name (or Type::name) to file and line index."""
    out: dict[str, tuple[Path, int]] = {}
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith(("impl", "}")):
                found = IMPL.match(line)
                owner = found.group(1) if found and " for " not in line else None
            hit = PUB_FN.match(line)
            if hit:
                if hit.group(1) and owner is None:
                    continue
                out[f"{owner}::{hit.group(2)}" if hit.group(1) else hit.group(2)] = (path, i)
    return out


def public_types(root: Path) -> set[str]:
    """Return the public types of src/."""
    found: set[str] = set()
    for path in (root / "src").glob("*.rs"):
        found.update(PUB_TYPE.findall(path.read_text(encoding="utf-8")))
    return found


def headings(root: Path, module: str) -> dict[str, str]:
    """Map of anchor to the section text of docs/methods/<module>.md."""
    path = root / "docs" / "methods" / f"{module}.md"
    if not path.is_file():
        return {}
    sections: dict[str, list[str]] = {}
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            current = slug(line[3:])
            sections[current] = []
        elif current is not None:
            sections[current].append(line)
    return {k: "\n".join(v) for k, v in sections.items()}


def method_target(root: Path, method: str) -> tuple[bool, str]:
    """Find `docs/methods/<module>.md#<heading>`; return the flag and the section text."""
    found = re.fullmatch(r"docs/methods/([\w\-]+)\.md#([\w\-]+)", method or "")
    if not found:
        return False, ""
    text = headings(root, found.group(1)).get(found.group(2))
    return text is not None, text or ""


def covers(entry_name: str, name: str) -> bool:
    """Tell if an entry `Type::*` covers every `Type::x`."""
    return entry_name == name or (entry_name.endswith("::*") and name.startswith(entry_name[:-1]))


def entry_of(functions: dict, name: str) -> dict | None:
    """Return the entry for a public name."""
    for key, value in functions.items():
        if covers(key, name):
            return value
    return None


def has_locator(ref: dict) -> bool:
    """Tell if a locator is real: not empty and not `missing`."""
    return str(ref.get("locator", "")).strip() not in ("", "missing")


def complete(root: Path, functions: dict, name: str, seen: tuple = ()) -> bool:
    """Tell if the entry of `name` is complete by the rule of the task."""
    entry = entry_of(functions, name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(root, functions, str(entry.get("of", "")), (*seen, name))
    ok, text = method_target(root, entry.get("method", ""))
    if kind in ("definition", "derived"):
        return ok and re.search(r"^(Definition|Derivation):", text, re.MULTILINE) is not None
    refs = entry.get("refs", [])
    return ok and any(r.get("read") in ("direct", "via") and has_locator(r) for r in refs)


def spec_citations(root: Path) -> list[tuple[Path, list[str], dict]]:
    """Citations of spec/*.yaml: file, functions and the keys of each citation."""
    out = []
    for path in sorted((root / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        names, cites, mode, cur = [], [], "", None
        for line in lines:
            if re.match(r"^[a-z_]+:", line):
                mode = line.split(":")[0]
                cur = None
                continue
            if mode == "functions" and line.strip().startswith("- "):
                names.append(line.strip()[2:].strip())
            if mode == "citations":
                pair = re.match(r"^\s*(?:- )?([a-z_]+):\s*(.*)$", line)
                if pair:
                    if line.lstrip().startswith("- "):
                        cur = {}
                        cites.append(cur)
                    if cur is not None:
                        cur[pair.group(1)] = pair.group(2).strip().strip("\"'")
        out.extend((path, names, c) for c in cites)
    return out


def check(root: Path) -> list[str]:
    """Return the list of problems."""
    d = load(root)
    names = public_names(root)
    problems = check_coverage(root, d, names)
    ctx = {"root": root, "d": d, "names": names, "types": public_types(root)}
    for key, entry in sorted(d["functions"].items()):
        problems.extend(check_entry(ctx, key, entry))
    for key, work in sorted(d["works"].items()):
        for need in ("kind", "authors", "title", "year", "checked"):
            if need not in work:
                problems.append(f"work {key}: write `{need}` in docs/bibliography/works.toml")
        if work.get("kind") not in WORK_KINDS:
            problems.append(f"work {key}: kind must be one of {', '.join(WORK_KINDS)}")
    problems.extend(check_specs(root, d["works"], d["functions"]))
    problems.extend(check_written(root, d, names))
    return problems


def check_coverage(root: Path, d: dict, names: dict) -> list[str]:
    """Check that each public function has an entry or a gap line, and the gap rules."""
    functions, gaps = d["functions"], d["gaps"]
    problems: list[str] = [
        f'{name}: no entry. Add ["{name}"] to docs/bibliography/functions.toml '
        "or a line `name<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(names)
        if entry_of(functions, name) is None and name not in gaps
    ]
    for name, reason in sorted(gaps.items()):
        if complete(root, functions, name):
            problems.append(
                f"{name}: is complete but is in docs/missing-citations.txt. Delete the line"
            )
        if name not in d["first"]:
            problems.append(f"{name}: is a gap but not in docs/bibliography/first-gaps.txt")
        if name not in names:
            problems.append(f"{name}: is in docs/missing-citations.txt but not in src/")
        if not reason:
            problems.append(f"{name}: write a reason after the tab in docs/missing-citations.txt")
    problems.extend(
        f"{name}: is in first-gaps.txt but not in src/" for name in d["first"] if name not in names
    )
    return problems


def check_entry(ctx: dict, key: str, entry: dict) -> list[str]:
    """Check one entry of functions.toml."""
    out = []
    functions = ctx["d"]["functions"]
    if key.endswith("::*"):
        if key[:-3] not in ctx["types"]:
            out.append(f"{key}: the type does not exist in src/")
    elif key not in ctx["names"]:
        out.append(f"{key}: the function does not exist in src/")
    kind = entry.get("kind")
    if kind not in KINDS:
        out.append(f"{key}: kind must be one of {', '.join(KINDS)}")
    if kind == "same-as":
        of = str(entry.get("of", ""))
        if entry_of(functions, of) is None or of == key:
            out.append(f'{key}: `of` must name another entry; write of = "<plain function>"')
        if entry.get("refs"):
            out.append(f"{key}: a same-as entry has no refs")
        return out
    ok, _ = method_target(ctx["root"], entry.get("method", ""))
    if not ok:
        out.append(
            f"{key}: the method is missing. "
            'Write `method = "docs/methods/<module>.md#<heading>"` and a `## <heading>` section'
        )
    for ref in entry.get("refs", []):
        out.extend(check_ref(key, ref, ctx["d"]["works"]))
    return out


def check_ref(key: str, ref: dict, works: dict) -> list[str]:
    """Check one ref of an entry."""
    out = []
    if ref.get("work") not in works:
        out.append(f"{key}: ref names no work: {ref.get('work')!r}. Add it to works.toml")
    if ref.get("read") not in READS:
        out.append(f"{key}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        out.append(f"{key}: ref role must be one of {', '.join(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        out.append(f"{key}: a via ref needs `via` = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and not has_locator(ref):
        out.append(f"{key}: a {ref.get('read')} ref to {ref.get('work')} needs a locator")
    return out


def check_specs(root: Path, works: dict, functions: dict) -> list[str]:
    """Find spec citations that say more than the register."""
    out = []
    for path, fnames, cite in spec_citations(root):
        if "work" not in cite:
            continue
        where = path.relative_to(root)
        if cite["work"] not in works:
            out.append(f"{where}: citation names no work: {cite['work']}")
            continue
        best = 0
        for fn in fnames:
            entry = entry_of(functions, fn) or {}
            for ref in entry.get("refs", []):
                if ref.get("work") == cite["work"]:
                    best = max(best, RANK.get(ref.get("read"), 0))
        if RANK.get(cite.get("read", "none"), 0) > best:
            out.append(
                f"{where}: citation of {cite['work']} says read {cite.get('read')}, more than the register"
            )
    return out


def work_text(work: dict) -> str:
    """One work in plain text."""
    authors = "; ".join(work.get("authors", []))
    parts = [f"{authors} ({work.get('year', '')}). {work.get('title', '')}."]
    where = work.get("container", "")
    if where:
        where += f" {work['volume']}" if "volume" in work else ""
        where += f"({work['issue']})" if "issue" in work else ""
        where += f", {work['pages']}" if "pages" in work else ""
        parts.append(where + ".")
    if "publisher" in work:
        parts.append(f"{work['publisher']}.")
    if "doi" in work:
        parts.append(f"doi:{work['doi']}")
    elif "url" in work:
        parts.append(work["url"])
    return " ".join(parts)


def read_words(read: str) -> str:
    """Return the read state in plain words."""
    return {
        "direct": "read directly by the authors of this crate",
        "via": "known through another work that was read",
        "none": "not read by the authors of this crate",
    }[read]


def bib_key_text(key: str, work: dict) -> str:
    """Return a BibTeX entry."""
    kind = {"paper": "article", "book": "book"}.get(work.get("kind"), "misc")
    fields = [
        ("author", " and ".join(work.get("authors", []))),
        ("title", work.get("title")),
        ("year", work.get("year")),
        ("journal" if kind == "article" else "howpublished", work.get("container")),
        ("volume", work.get("volume")),
        ("number", work.get("issue")),
        ("pages", work.get("pages")),
        ("publisher", work.get("publisher")),
        ("doi", work.get("doi")),
        ("url", work.get("url")),
    ]
    body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields if v not in (None, ""))
    return f"@{kind}{{{key},\n{body}}}\n"


def used_by(functions: dict) -> dict[str, list[tuple[str, str]]]:
    """Map of work key to (function, read) pairs."""
    out: dict[str, list[tuple[str, str]]] = {}
    for name, entry in sorted(functions.items()):
        for ref in entry.get("refs", []):
            out.setdefault(ref.get("work", ""), []).append((name, ref.get("read", "none")))
    return out


def bibliography_page(d: dict, names: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    works, functions, gaps = d["works"], d["functions"], d["gaps"]
    use = used_by(functions)
    lines = [
        "# Sources and methods",
        "",
        "Each public function names the source of its method and a section that tells how it works inside.",
        "A gap stays on this page until it is closed. Generated by `tools/bibliography.py --write`.",
        "",
        "## Works",
        "",
    ]
    for key in sorted(works):
        lines += [f"### {key}", "", work_text(works[key]), ""]
        lines.append(f"Publication data checked: {works[key].get('checked', 'no')}.")
        lines.append("")
        for fn, read in use.get(key, []):
            lines.append(f"- `{fn}`: {read_words(read)}.")
        lines.append("")
    lines += ["## Functions with a gap", ""]
    lines += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["None."]
    lines.append("")
    return "\n".join(lines)


def refs_block(d: dict, name: str, entry: dict) -> list[str]:
    """Return the lines of the `# References` part of a rustdoc."""
    works = d["works"]
    out = ["/// # References", "///"]
    if entry["kind"] == "same-as":
        out.append(f"/// Same method as [`{entry['of']}`]; see there.")
        return out
    sect = entry.get("method", "docs/methods/missing.md#missing").split("#")
    out.append(f"/// Method: section `{sect[1]}` of `{sect[0]}`. Kind: {entry['kind']}.")
    for ref in entry.get("refs", []):
        if ref.get("work") not in works:
            continue
        work = works[ref["work"]]
        first = work["authors"][0].split(",")[0]
        more = " and others" if len(work["authors"]) > 1 else ""
        out.append(
            f"/// - {first}{more} ({work['year']}), {work['title']}"
            f" ({ref.get('role')}; {read_words(ref.get('read', 'none'))}; locator: {ref.get('locator', 'missing')})."
        )
    if entry.get("note"):
        out.append("///")
        out.append(f"/// Note: {entry['note']}")
    return out


def rewrite_doc(lines: list[str], at: int, block: list[str] | None) -> list[str]:
    """Replace the `# References` part of the doc comment that ends before line `at`."""
    start = at
    while start > 0 and (
        lines[start - 1].strip().startswith("///") or lines[start - 1].strip().startswith("#[")
    ):
        start -= 1
    doc = lines[start:at]
    indent = re.match(r"\s*", lines[at]).group(0)
    attrs = [i for i, x in enumerate(doc) if x.strip().startswith("#[")]
    end = attrs[0] if attrs else len(doc)
    text = doc[:end]
    for i, line in enumerate(text):
        if line.strip() == "/// # References":
            stop = len(text)
            for j in range(i + 1, len(text)):
                if (
                    text[j].strip() == "///"
                    and j + 1 < len(text)
                    and text[j + 1].strip().startswith("/// # ")
                ):
                    stop = j
                    break
            text = text[: i - 1] + text[stop:]
            break
    if block and text:
        add = [indent + "///"] + [indent + x for x in block]
        pos = len(text)
        for i, line in enumerate(text):
            if line.strip() == "/// # Examples":
                pos = i - 1 if i > 0 and text[i - 1].strip() == "///" else i
                break
        text = text[:pos] + add + text[pos:]
    return lines[:start] + text + doc[end:] + lines[at:]


def written_files(root: Path, d: dict, names: dict) -> dict[Path, str]:
    """Return the expected text of each file that --write makes."""
    out: dict[Path, str] = {}
    works, functions, gaps = d["works"], d["functions"], d["gaps"]
    out[root / "docs" / "bibliography" / "works.bib"] = "\n".join(
        bib_key_text(k, works[k]) for k in sorted(works)
    )
    out[root / "docs" / "pages" / "bibliography.md"] = bibliography_page(d, names)
    by_file: dict[Path, list[tuple[int, str]]] = {}
    for name, (path, idx) in names.items():
        by_file.setdefault(path, []).append((idx, name))
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for idx, name in sorted(items, reverse=True):
            entry = entry_of(functions, name)
            block = (
                refs_block(d, name, entry) if entry and complete(root, functions, name) else None
            )
            if entry and block is None and name not in gaps:
                block = refs_block(d, name, entry)
            lines = rewrite_doc(lines, idx, block)
        out[path] = "\n".join(lines) + "\n"
    page = root / "docs" / "pages" / "functions.md"
    if page.is_file():
        out[page] = functions_page(page.read_text(encoding="utf-8"), d, names)
    readme = root / "README.md"
    if readme.is_file():
        out[readme] = readme_text(readme.read_text(encoding="utf-8"), d, names)
    return out


def sources_line(d: dict, name: str) -> str:
    """Return the Sources line of one function."""
    entry = entry_of(d["functions"], name)
    if name in d["gaps"]:
        return f"{SOURCES_MARK} gap: {d['gaps'][name]}. See the [bibliography](bibliography.md)."
    if entry is None:
        return ""
    if entry["kind"] == "same-as":
        return f"{SOURCES_MARK} same method as `{entry['of']}`."
    module, anchor = entry["method"].removeprefix("docs/methods/").split(".md#")
    works = ", ".join(sorted({r["work"] for r in entry.get("refs", [])})) or "none"
    return (
        f"{SOURCES_MARK} {entry['kind']}; method: [{anchor}](../methods/{module}.md#{anchor}); "
        f"works: {works}. See the [bibliography](bibliography.md)."
    )


def functions_page(text: str, d: dict, names: dict) -> str:
    """Put a Sources line below the heading of each function."""
    lines = [x for x in text.splitlines() if not x.startswith(SOURCES_MARK)]
    out = []
    for i, line in enumerate(lines):
        out.append(line)
        if line.startswith("### "):
            name = line[4:].strip()
            if name in names or name in d["gaps"]:
                new = sources_line(d, name)
                if new:
                    out += ["", new]
                    if i + 1 < len(lines) and lines[i + 1].strip():
                        out.append("")
    return re.sub(r"\n{3,}", "\n\n", "\n".join(out)) + "\n"


def counts(d: dict, names: dict) -> tuple[int, int, int]:
    """Total public functions, complete ones and gaps."""
    done = sum(1 for n in names if n not in d["gaps"] and entry_of(d["functions"], n) is not None)
    return len(names), done, len(d["gaps"])


def readme_text(text: str, d: dict, names: dict) -> str:
    """Put one line with the true counts into README.md."""
    total, done, gaps = counts(d, names)
    line = (
        f"{README_MARK} Sources: {done} of {total} public functions show their method and sources; "
        f"{gaps} are open gaps. See the [bibliography](docs/pages/bibliography.md)."
    )
    lines = [x for x in text.splitlines() if not x.startswith(README_MARK)]
    for i, x in enumerate(lines):
        if x.startswith("See the [library page]"):
            lines[i + 1 : i + 1] = ["", line]
            break
    else:
        lines += ["", line]
    return re.sub(r"\n{3,}", "\n\n", "\n".join(lines)) + "\n"


def check_written(root: Path, d: dict, names: dict) -> list[str]:
    """Find written files that differ from what --write gives."""
    out = []
    for path, text in written_files(root, d, names).items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if have != text:
            out.append(
                f"{path.relative_to(root)}: differs from the generated text. Run tools/bibliography.py --write"
            )
    return out


def main(argv: list[str]) -> int:
    """Entry point."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        d = load(root)
        for path, text in written_files(root, d, public_names(root)).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
        return 0
    if "--check" in argv:
        problems = check(root)
        for p in problems:
            print(f"FAILED: {p}")
        if not problems:
            print("bibliography register ok")
        return 1 if problems else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
