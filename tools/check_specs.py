"""Check that each public function of the crate has a spec file under spec/.

Standard library only. Run it as: python3 -I tools/check_specs.py
It fails when a `pub fn` that a user can call is in no spec, when a spec names a function that does
not exist, when a required key is missing, or when a `test` file does not exist.
Spec files use a small YAML subset: `key: scalar`, `key: |` block text, `key:` followed by a list
of scalars (`- text`) or a list of maps (`- key: text` and `  key: text`).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = ("band", "complex", "direct", "fast", "spiral", "uncertainty", "zoom")
KEYS = (
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
)
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+([A-Za-z_]\w*)", re.MULTILINE)
PAIR = re.compile(r"^([a-z_]+):\s+(.*)$")

Spec = dict[str, object]


class SpecError(Exception):
    """A spec line that the small parser does not know."""


def scalar(text: str) -> str:
    """Strip blanks and one pair of quotes."""
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def block(lines: list[str], i: int) -> tuple[str, int]:
    """Read the indented lines of a `|` block that start at line `i`."""
    out = []
    while i < len(lines) and (lines[i].startswith(" ") or not lines[i].strip()):
        out.append(lines[i].strip())
        i += 1
    return "\n".join(out).strip(), i


def add_item(items: list[object], stripped: str) -> None:
    """Add one `- ...` or continuation line to a list."""
    if stripped.startswith("- "):
        pair = PAIR.match(stripped[2:])
        items.append({pair.group(1): scalar(pair.group(2))} if pair else scalar(stripped[2:]))
        return
    pair = PAIR.match(stripped)
    last = items[-1] if items else None
    if not pair or not isinstance(last, dict):
        message = f"not a list item: {stripped!r}"
        raise SpecError(message)
    last[pair.group(1)] = scalar(pair.group(2))


def items_of(lines: list[str], i: int) -> tuple[list[object], int]:
    """Read the list that starts at line `i`."""
    items: list[object] = []
    while i < len(lines) and (lines[i].startswith(" ") or not lines[i].strip()):
        if lines[i].strip():
            add_item(items, lines[i].strip())
        i += 1
    return items, i


def parse(text: str) -> Spec:
    """Return a dict of the spec subset; raise SpecError on a line it does not know."""
    data: Spec = {}
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        match = re.match(r"^([a-z_]+):(?:\s+(.*))?$", line)
        if not match:
            message = f"line {i}: not a top-level key: {line!r}"
            raise SpecError(message)
        key, rest = match.group(1), (match.group(2) or "").strip()
        if rest == "|":
            data[key], i = block(lines, i)
        elif rest:
            data[key] = scalar(rest)
        else:
            data[key], i = items_of(lines, i)
    return data


def public_functions() -> dict[str, str]:
    """Map each `pub fn` name of the seven modules to its module."""
    found = {}
    for module in SOURCES:
        text = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
        for name in PUB_FN.findall(text):
            found[name] = module
    return found


def check_fixture(where: Path, fixture: str, problems: list[str]) -> None:
    """Check the fixture file and the function name of a spec."""
    if fixture == "none":
        return
    file_name, _, column = fixture.partition(" ")
    path = ROOT / file_name
    if not path.is_file():
        problems.append(f"{where}: fixture file {file_name} does not exist")
    elif not re.search(rf"^{re.escape(column)}\t", path.read_text(encoding="utf-8"), re.MULTILINE):
        problems.append(f"{where}: fixture function {column} is not in {file_name}")


def as_list(value: object) -> list[object]:
    """Return the value when it is a list, else an empty list."""
    return value if isinstance(value, list) else []


def check_lists(where: Path, data: Spec, problems: list[str]) -> None:
    """Check the citations and the validation items of a spec."""
    for entry in as_list(data.get("citations", [])):
        if not isinstance(entry, dict) or set(entry) - {"work"} != {"source", "locator", "read"}:
            problems.append(f"{where}: a citation needs source, locator and read")
        elif entry["read"] not in ("direct", "none"):
            problems.append(f"{where}: citation read must be direct or none")
    for entry in as_list(data.get("validation", [])):
        if not isinstance(entry, dict) or set(entry) != {"route", "what", "test"}:
            problems.append(f"{where}: a validation item needs route, what and test")
            continue
        if entry["route"] not in ("O", "S", "X", "P"):
            problems.append(f"{where}: validation route must be O, S, X or P")
        test_file = str(entry["test"]).split("::")[0]
        if not (ROOT / test_file).is_file():
            problems.append(f"{where}: test file {test_file} does not exist")


def check_spec(path: Path, data: Spec, public: dict[str, str], problems: list[str]) -> None:
    """Check one parsed spec."""
    where = path.relative_to(ROOT)
    missing = [key for key in KEYS if data.get(key) in ("", [], None)]
    problems.extend(f"{where}: missing key {key}" for key in missing)
    functions = data.get("functions", [])
    names = functions if isinstance(functions, list) else []
    unknown = [name for name in names if name not in public]
    problems.extend(f"{where}: function {name} does not exist" for name in unknown)
    check_fixture(where, str(data.get("fixture", "none")), problems)
    check_lists(where, data, problems)


def main() -> int:
    """Run all checks; return the exit code."""
    public = public_functions()
    problems: list[str] = []
    covered: set[str] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for path in specs:
        try:
            data = parse(path.read_text(encoding="utf-8"))
        except SpecError as error:
            problems.append(f"{path.relative_to(ROOT)}: {error}")
            continue
        check_spec(path, data, public, problems)
        functions = data.get("functions", [])
        covered.update(functions if isinstance(functions, list) else [])
    problems.extend(
        f"src/{module}.rs: pub fn {name} is in no spec"
        for name, module in sorted(public.items())
        if name not in covered
    )
    for problem in problems:
        sys.stderr.write(problem + "\n")
    if problems:
        return 1
    sys.stdout.write(f"{len(specs)} spec files cover {len(public)} public functions\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
