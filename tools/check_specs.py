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
    "name", "module", "status", "functions", "signatures", "summary", "fixture",
    "formula", "range_note", "citations", "validation", "types",
)
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+([A-Za-z_]\w*)", re.MULTILINE)


def scalar(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def parse(text):
    """Return a dict of the spec subset; raise ValueError on a line it does not know."""
    data = {}
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip() or line.lstrip().startswith("#"):
            i += 1
            continue
        match = re.match(r"^([a-z_]+):(?:\s+(.*))?$", line)
        if not match:
            raise ValueError(f"line {i + 1}: not a top-level key: {line!r}")
        key, rest = match.group(1), (match.group(2) or "").strip()
        i += 1
        if rest == "|":
            block = []
            while i < len(lines) and (lines[i].startswith(" ") or not lines[i].strip()):
                block.append(lines[i].strip())
                i += 1
            data[key] = "\n".join(block).strip()
        elif rest:
            data[key] = scalar(rest)
        else:
            items = []
            while i < len(lines) and (lines[i].startswith(" ") or not lines[i].strip()):
                item = lines[i]
                i += 1
                if not item.strip():
                    continue
                stripped = item.strip()
                if stripped.startswith("- "):
                    body = stripped[2:]
                    pair = re.match(r"^([a-z_]+):\s+(.*)$", body)
                    items.append({pair.group(1): scalar(pair.group(2))} if pair else scalar(body))
                else:
                    pair = re.match(r"^([a-z_]+):\s+(.*)$", stripped)
                    if not pair or not items or not isinstance(items[-1], dict):
                        raise ValueError(f"line {i}: not a list item: {item!r}")
                    items[-1][pair.group(1)] = scalar(pair.group(2))
            data[key] = items
    return data


def public_functions():
    found = {}
    for module in SOURCES:
        text = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
        for name in PUB_FN.findall(text):
            found[name] = module
    return found


def check_spec(path, data, public, problems):
    where = path.relative_to(ROOT)
    for key in KEYS:
        if key not in data or data[key] in ("", [], None):
            problems.append(f"{where}: missing key {key}")
    functions = data.get("functions", [])
    for name in functions if isinstance(functions, list) else []:
        if name not in public:
            problems.append(f"{where}: function {name} does not exist")
    fixture = data.get("fixture", "none")
    if fixture != "none":
        file_name, _, column = fixture.partition(" ")
        fixture_path = ROOT / file_name
        if not fixture_path.is_file():
            problems.append(f"{where}: fixture file {file_name} does not exist")
        elif not re.search(rf"^{re.escape(column)}\t", fixture_path.read_text(encoding="utf-8"), re.MULTILINE):
            problems.append(f"{where}: fixture function {column} is not in {file_name}")
    for entry in data.get("citations", []):
        if not isinstance(entry, dict) or set(entry) != {"source", "locator", "read"}:
            problems.append(f"{where}: a citation needs source, locator and read")
        elif entry["read"] not in ("direct", "none"):
            problems.append(f"{where}: citation read must be direct or none")
    for entry in data.get("validation", []):
        if not isinstance(entry, dict) or set(entry) != {"route", "what", "test"}:
            problems.append(f"{where}: a validation item needs route, what and test")
            continue
        if entry["route"] not in ("O", "S", "X", "P"):
            problems.append(f"{where}: validation route must be O, S, X or P")
        test_file = entry["test"].split("::")[0]
        if not (ROOT / test_file).is_file():
            problems.append(f"{where}: test file {test_file} does not exist")


def main():
    public = public_functions()
    problems = []
    covered = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for path in specs:
        try:
            data = parse(path.read_text(encoding="utf-8"))
        except ValueError as error:
            problems.append(f"{path.relative_to(ROOT)}: {error}")
            continue
        check_spec(path, data, public, problems)
        functions = data.get("functions", [])
        covered.update(functions if isinstance(functions, list) else [])
    for name, module in sorted(public.items()):
        if name not in covered:
            problems.append(f"src/{module}.rs: pub fn {name} is in no spec")
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"{len(specs)} spec files cover {len(public)} public functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
