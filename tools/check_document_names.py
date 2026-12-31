"""Audit document API names against declarations, and reject machine references.

All repository Markdown and spec YAML are inventoried. Exclusions below skip API
names only: policy, historical evidence and source texts are not language APIs.
Machine checks still read every document. Generated and third-party trees are
excluded because their upstream text is not authored documentation.
"""

import re
import subprocess
import sys
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXCLUSIONS = {
    "AGENTS.md": "Repository policy, not a language API.",
    "CLAUDE.md": "Repository policy, not a language API.",
    "WORKER_RULES.md": "Repository policy, not a language API.",
    "CHANGELOG*": "Historical names describe past changes.",
    "CHANGELOG.d/*": "Historical change entries.",
    "PROVENANCE*": "Source titles and licence records.",
    "PROVENANCE.d/*": "Source titles and licence records.",
    "docs/sverif/*": "Fixed criteria and historical findings can name absent APIs.",
    "docs/worker-notes/*": "Execution records, not API instructions.",
    "docs/sources/*": "Permitted source copy, not our API contract.",
    "docs/bibliography/*": "Citation instructions and source locators.",
    "docs/language-coverage.md": "Explicit absent API names and wildcard exceptions.",
    "go/CHANGELOG.md": "Historical changes.",
}
TREES = {".git", "target", "vendor", "node_modules", ".venv", "generated"}
PAGES = {
    "docs/c-api.md": "c", "capi/README.md": "c",
    "docs/ada.md": "ada", "docs/perl.md": "perl",
    "docs/matlab.md": "matlab", "docs/excel.md": "excel",
    "docs/excel-xll.md": "xll", "wasm/js/README.md": "js",
}
FOLDERS = {
    "go": "go", "python": "python", "ada": "ada", "perl": "perl",
    "matlab": "matlab", "excel": "excel", "excel-xll": "xll", "r": "r",
    "java": "java", "csharp": "csharp", "fortran": "fortran", "cobol": "cobol",
    "kotlin": "kotlin", "php": "php", "swift": "swift", "vb": "vb",
}
# Only declaration syntax supplies names, never prose, tests, or function calls.
DECLARATIONS = {
    "rust": ("src/**/*.rs", r"\bpub (?:const )?(?:fn|struct|enum|trait) (\w+)"),
    "c": ("capi/include/*.h", r"\b(rm_\w+)\b"),
    "js": ("wasm/js/index.d.ts", r"\b(\w+)\s*\("),
    "python": ("python/pyrmathczt/*.py", r"^(?:def|class) (\w+)"),
    "go": ("go/*.go", r"^(?:func|type) (\w+)"),
    "ada": ("ada/src/*.ads", r"\b(?:function|procedure|type)\s+(\w+)"),
    "perl": ("perl/lib/**/*.pm", r"\bsub (\w+)"),
    "matlab": ("matlab/generated/+ricemath/+czt/*.m", r"\bfunction\s+(?:\[[^\]]*\]|\w+)\s*=\s*(\w+)"),
    "excel": ("excel/src/functions.ts", r"\bexport function (\w+)"),
    "xll": ("excel-xll/src/udf_list.h", r'UDF\([^,]+,[^,]+,\s*"CZT\.([A-Z0-9_]+)"'),
    "r": ("r/R/*.R", r"^(\w+)\s*<-\s*function"),
    "java": ("java/src/main/java/**/*.java", r"\bpublic static [\w<>\[\]]+ (\w+)\s*\("),
    "csharp": ("csharp/src/*.cs", r"\bpublic static [\w?<>\[\](), ]+? (\w+)\s*(?:<[^>]+>)?\("),
    "fortran": ("fortran/src/*.f90", r"\b(?:function|subroutine)\s+(\w+)|public\s*::\s*(\w+)"),
    "cobol": ("cobol/copy/*.cpy", r"\b(rm_czt_\w+)\b"),
    "kotlin": ("kotlin/src/main/**/*.kt", r"\bfun (\w+)\s*\("),
    "php": ("php/src/*.php", r"\bpublic static function (\w+)"),
    "swift": ("swift/Sources/RiceMathCzt/*.swift", r"\bpublic func (\w+)"),
    "vb": ("vb/src/**/*.vb", r"\bPublic (?:Shared )?(?:Function|Sub) (\w+)"),
}
FAMILY = re.compile(
    r"\b(?:rm_czt_)?(?:czt|frft|dtft|zoom_?fft|band_?frequenc|amplitude_?phase)\w*", re.I
)
MACHINE = re.compile(
    r"(?<![\w:/])/(?:home|Users|root|data|tmp|private/var)/[^\s`<>]+"
    r"|(?<![\w/])[A-Za-z]:[\\/][^\s`<>]+|\\\\[\w.-]+\\[^\s`<>]+"
    r"|\b(?:dev-\d+|(?:build|worker|runner|host|machine)-[A-Za-z0-9]+)\b"
    r"|\b(?:Intel\s+(?:Core|Xeon)|AMD\s+(?:Ryzen|EPYC))\b", re.I
)


def inventory() -> list[Path]:
    """List authored document paths through the tracked-file index."""
    result = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"],
                            cwd=ROOT, capture_output=True, text=True, check=True)
    return sorted({Path(p) for p in result.stdout.splitlines()
                   if Path(p).suffix in {".md", ".yaml", ".rst", ".adoc"}
                   and not TREES.intersection(Path(p).parts)
                   and (ROOT / p).is_file()})


def exports() -> dict[str, set[str]]:
    """Read declarations of each binding, without test files."""
    out = {}
    for language, (pattern, expression) in DECLARATIONS.items():
        names = set()
        for path in ROOT.glob(pattern):
            if "test" not in path.name.lower() and "tests" not in path.parts:
                names.update(m.group(1) for m in re.finditer(expression, path.read_text(), re.M | re.I) if m.group(1))
                names.update(m.group(2) for m in re.finditer(expression, path.read_text(), re.M | re.I) if m.lastindex == 2 and m.group(2))
        out[language] = names
    for language, pattern in {"java": "java/src/main/java/**/*.java", "csharp": "csharp/src/*.cs", "php": "php/src/*.php", "swift": "swift/Sources/RiceMathCzt/*.swift"}.items():
        for path in ROOT.glob(pattern):
            out[language].update(re.findall(r"\b(?:class|struct|enum|record) (?!struct\b)(\w+)", path.read_text()))
    perl = (ROOT / "perl/lib/Math/RiceMath/Czt.pm").read_text()
    table = perl.split("my @TABLE = (", 1)[1].split("\n);", 1)[0]
    base = set(re.findall(r"\[\s*'(\w+)'", table))
    out["perl"] |= base | {name + "_f32" for name in base}
    for path in ROOT.glob("ada/examples/*.ads"):
        out["ada"].update(re.findall(r"\bpackage (\w+) is", path.read_text(), re.I))
    worksheet = {re.sub(r"(?<=[a-z])(?=[A-Z])", "_", n).upper() for n in out["excel"]}
    out["excel"] |= worksheet
    out["vb"] |= out["csharp"]  # The VB page calls the public .NET assembly.
    out["kotlin"] |= {"CztException", "AmplitudePhase", "AmplitudePhase32"} & out["java"]
    out["cobol"] |= out["c"]  # CALL uses the C symbols directly.
    return out


def language_of(path: str) -> str:
    """Choose the page language; repository methods and specs use Rust."""
    return PAGES.get(path, FOLDERS.get(path.split("/")[0], "rust"))


def faults(path: str, text: str, have: dict[str, set[str]]) -> list[str]:
    """Check machine forms everywhere, and API names outside explicit exclusions."""
    # The immutable verification report quotes prior commands and scan patterns.
    machine_text = text
    if path == "docs/sverif/report.md":
        machine_text = machine_text.replace("/tmp/czt-sverif-docs-tmp", "TEMP").replace("build-host name forms", "host forms")
    errors = [f"{path}: machine reference: {m[0]}" for m in MACHINE.finditer(machine_text)]
    if any(fnmatch(path, pattern) for pattern in EXCLUSIONS):
        return errors
    language = language_of(path)
    fence = language
    in_code = False
    for number, line in enumerate(text.splitlines(), 1):
        if path == "docs/fourier-extensions.md" and line == "## JavaScript":
            language = fence = "js"
        if path.startswith("docs/guide/") and "Python reports" in line:
            fence = "python"
        if line.startswith("```"):
            tag = line[3:].strip()
            in_code = not in_code
            fence = {"javascript": "js", "typescript": "js", "ts": "js"}.get(tag, tag) if tag else language
            if path == "docs/excel.md" and fence == "js":
                fence = "excel"
            continue
        if fence not in have:
            continue
        # URLs, file paths, package names and prose acronyms are not function references.
        line = re.sub(r"https?://\S+|\[[^\]]*\]\([^)]*\)", "", line)
        line = re.sub(r"(?:import|from|package|use|with) [^;]+", "", line)
        chunks = [line] if in_code else re.findall(r"`([^`]+)`", line)
        # Rust-to-binding tables explicitly label their first column as Rust.
        if line.startswith("|") and language == "go" and line.count("|") == 4 and re.match(r"\| `(?:czt|frft|dtft|zoom|band|amplitude)", line):
            chunks = re.findall(r"`([^`]+)`", "|".join(line.split("|")[2:]))
            for name in re.findall(r"`([^`]+)`", line.split("|")[1]):
                errors += unknown(path, number, name, "rust", have)
        for chunk in chunks:
            for name in FAMILY.findall(chunk):
                if name == "Czt" and ("Math::RiceMath::Czt" in chunk or "Math::RiceMath::Czt" in line):
                    continue
                if path == "go/README.md" and name in have["rust"] and not in_code:
                    errors += unknown(path, number, name, "rust", have)
                    continue
                if path == "go/README.md" and chunk == "czt":
                    continue
                if path == "docs/excel.md" and name.islower() and name in have["rust"]:
                    errors += unknown(path, number, name, "rust", have)
                    continue
                if name in {"CztError", "Czt_Example"} and name in have.get(fence, set()):
                    continue
                if re.search(rf"[\w/-]{re.escape(name)}|{re.escape(name)}[/.\-]|{re.escape(name)}::", chunk):
                    continue
                errors += unknown(path, number, name, "excel" if "CZT." + name in chunk else fence, have)
    return errors


def unknown(path: str, number: int, name: str, language: str,
            have: dict[str, set[str]]) -> list[str]:
    """Resolve an exact spelling in its language (Ada and Excel ignore case)."""
    if name.startswith("CZT."):
        language = "excel"
    if name.startswith("rm_czt_"):
        language = "c"
    if language in {"c", "cobol"} and not name.startswith("rm_"):
        # These pages use the unprefixed Rust function in explanatory prose.
        name = "rm_czt_" + name
        language = "c"
    if language in {"ada", "excel", "xll", "fortran", "vb"}:
        present = name.lower() in {n.lower() for n in have[language]}
    else:
        present = name in have[language]
    return [] if present else [f"{path}:{number}: absent {language} name: {name}"]


def main() -> None:
    """Run the audit and optionally its mutation controls."""
    have = exports()
    errors = []
    paths = inventory()
    for path in paths:
        errors += faults(path.as_posix(), (ROOT / path).read_text(), have)
    if "--self-test" in sys.argv:
        assert faults("python/README.md", "`czt_typo()`", have)
        assert faults("python/README.md", "`cztSpiral()`", have)
        assert not faults("python/README.md", "`czt_spiral()`", have)
        assert faults("docs/methods/fast.md", "`czt_missing`", have)
        assert faults("docs/sverif/report.md", "build-" + "host123", have)
        assert faults("docs/methods/fast.md", "/" + "home/example/project", have)
        assert faults("README.md", "AMD " + "Ryzen 1234", have)
    if errors:
        sys.exit("\n".join(errors))
    print(f"document names: ok, {len(paths)} documents; {len(EXCLUSIONS)} explained exclusions")


if __name__ == "__main__":
    main()
