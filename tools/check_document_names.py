"""Audit document API names against declarations, and reject machine references.

All repository Markdown and spec YAML are inventoried. Exclusions below skip API
names only: policy, historical evidence and source texts are not language APIs.
Machine checks still read every document. Generated and third-party trees are
excluded because their upstream text is not authored documentation.
"""

import asyncio
import re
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
    "docs/c-api.md": "c",
    "capi/README.md": "c",
    "docs/ada.md": "ada",
    "docs/perl.md": "perl",
    "docs/matlab.md": "matlab",
    "docs/excel.md": "excel",
    "docs/excel-xll.md": "xll",
    "wasm/js/README.md": "js",
}
FOLDERS = {
    "go": "go",
    "python": "python",
    "ada": "ada",
    "perl": "perl",
    "matlab": "matlab",
    "excel": "excel",
    "excel-xll": "xll",
    "r": "r",
    "java": "java",
    "csharp": "csharp",
    "fortran": "fortran",
    "cobol": "cobol",
    "kotlin": "kotlin",
    "php": "php",
    "swift": "swift",
    "vb": "vb",
    "blood": "blood",
}
# Only declaration syntax supplies names, never prose, tests, or function calls.
DECLARATIONS = {
    "rust": ("src/**/*.rs", r"\bpub (?:const )?(?:fn|struct|enum|trait) (\w+)"),
    "c": ("capi/include/*.h", r"\b(rm_\w+)\b"),
    "js": ("wasm/js/*.d.ts", r"\b(\w+)\s*\(|\bexport (?:class|interface|type) (\w+)"),
    "python": ("python/pyrmathczt/*.py", r"^(?:def|class) (\w+)"),
    "go": ("go/*.go", r"^(?:func|type) (\w+)"),
    "ada": ("ada/src/*.ads", r"\b(?:function|procedure|type)\s+(\w+)"),
    "perl": ("perl/lib/**/*.pm", r"\bsub (\w+)"),
    "matlab": (
        "matlab/generated/+ricemath/+czt/*.m",
        r"\bfunction\s+(?:\[[^\]]*\]|\w+)\s*=\s*(\w+)",
    ),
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
    "blood": ("blood/czt/*.blood", r"^pub fn (\w+)"),
    "vb": ("vb/src/**/*.vb", r"\bPublic (?:Shared )?(?:Function|Sub) (\w+)"),
}
FAMILY = re.compile(
    r"\b(?:rm_czt_)?(?:czt|frft|dtft|zoom_?fft|band_?frequenc|amplitude_?phase)\w*"
    r"|\b(?-i:Direct|ScratchLen|Spiral|Batch|NewComplex|createCzt|status_message)\w*",
    re.IGNORECASE,
)
MACHINE = re.compile(
    r"(?<![\w:/])/(?:home|Users|root|data|tmp|private/var)/[^\s`<>]+"
    r"|(?<![\w/])[A-Za-z]:[\\/][^\s`<>]+|\\\\[\w.-]+\\[^\s`<>]+"
    r"|\b(?:dev-\d+|(?:build|worker|runner|host|machine)-[A-Za-z0-9]+)\b"
    r"|\b(?:Intel\s+(?:Core|Xeon)|AMD\s+(?:Ryzen|EPYC))\b",
    re.IGNORECASE,
)


async def tracked_paths() -> str:
    """Read the Git index, without walking build or dependency folders."""
    process = await asyncio.create_subprocess_exec(
        "git",
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
    )
    stdout, _ = await asyncio.wait_for(process.communicate(), timeout=10)
    if process.returncode:
        sys.exit("document inventory: git ls-files failed")
    return stdout.decode()


def inventory() -> list[Path]:
    """List authored document paths through the tracked-file index."""
    result = asyncio.run(tracked_paths())
    return sorted(
        {
            Path(p)
            for p in result.splitlines()
            if Path(p).suffix in {".md", ".yaml", ".rst", ".adoc"}
            and not TREES.intersection(Path(p).parts)
            and (ROOT / p).is_file()
        }
    )


def exports() -> dict[str, set[str]]:
    """Read declarations of each binding, without test files."""
    out = {}
    for language, (pattern, expression) in DECLARATIONS.items():
        names = set()
        for path in ROOT.glob(pattern):
            if "test" not in path.name.lower() and "tests" not in path.parts:
                names.update(
                    m.group(1)
                    for m in re.finditer(expression, path.read_text(), re.MULTILINE | re.IGNORECASE)
                    if m.group(1)
                )
                names.update(
                    m.group(2)
                    for m in re.finditer(expression, path.read_text(), re.MULTILINE | re.IGNORECASE)
                    if m.lastindex == 2 and m.group(2)
                )
        out[language] = names
    for language, pattern in {
        "java": "java/src/main/java/**/*.java",
        "csharp": "csharp/src/*.cs",
        "php": "php/src/*.php",
        "swift": "swift/Sources/RiceMathCzt/*.swift",
    }.items():
        for path in ROOT.glob(pattern):
            out[language].update(
                re.findall(r"\b(?:class|struct|enum|record) (?!struct\b)(\w+)", path.read_text())
            )
    perl = (ROOT / "perl/lib/Math/RiceMath/Czt.pm").read_text()
    table = perl.split("my @TABLE = (", 1)[1].split("\n);", 1)[0]
    base = set(re.findall(r"\[\s*'(\w+)'", table))
    out["perl"] |= base | {name + "_f32" for name in base}
    for path in ROOT.glob("ada/examples/*.ads"):
        out["ada"].update(re.findall(r"\bpackage (\w+) is", path.read_text(), re.IGNORECASE))
    worksheet = {re.sub(r"(?<=[a-z])(?=[A-Z])", "_", n).upper() for n in out["excel"]}
    out["excel"] |= worksheet
    out["blood"] |= out["rust"]  # The Blood page names the Rust functions that Blood omits.
    out["vb"] |= out["csharp"]  # The VB page calls the public .NET assembly.
    out["kotlin"] |= {"CztException", "AmplitudePhase", "AmplitudePhase32"} & out["java"]
    out["cobol"] |= out["c"]  # CALL uses the C symbols directly.
    return out


def language_of(path: str) -> str:
    """Choose the page language; repository methods and specs use Rust."""
    return PAGES.get(path, FOLDERS.get(path.split("/", 1)[0], "rust"))


def faults(path: str, text: str, have: dict[str, set[str]]) -> list[str]:
    """Check machine forms everywhere, and API names outside explicit exclusions."""
    # The immutable verification report quotes prior commands and scan patterns.
    machine_text = text
    if path == "docs/sverif/report.md":
        machine_text = machine_text.replace("/" + "tmp/czt-sverif-docs-tmp", "TEMP").replace(
            "build-host name forms", "host forms"
        )
    errors = [f"{path}: machine reference: {m[0]}" for m in MACHINE.finditer(machine_text)]
    if any(fnmatch(path, pattern) for pattern in EXCLUSIONS):
        return errors
    return errors + name_faults(path, text, have)


def api_lines(path: str, text: str) -> list[tuple[int, str]]:
    """Keep spec function and signature fields; retain every Markdown line."""
    lines = list(enumerate(text.splitlines(), 1))
    if not path.startswith("spec/"):
        return lines
    selected = []
    spec_field = ""
    for number, raw in lines:
        field = re.match(r"^(\w+):", raw)
        if field:
            spec_field = field[1]
        if spec_field in {"functions", "signatures"}:
            selected.append((number, raw))
    return selected


def name_faults(path: str, text: str, have: dict[str, set[str]]) -> list[str]:
    """Resolve names in prose literals, table cells and language code fences."""
    errors = []
    language = language_of(path)
    fence, in_code = language, False
    for number, raw in api_lines(path, text):
        if path == "docs/fourier-extensions.md" and raw == "## JavaScript":
            language = fence = "js"
        if path.startswith("docs/guide/") and "Python reports" in raw:
            fence = "python"
        if raw.startswith("```"):
            tag = raw[3:].strip()
            in_code = not in_code
            fence = {"javascript": "js", "typescript": "js", "ts": "js"}.get(tag, tag)
            fence = fence if in_code else language
            if path == "docs/excel.md" and fence == "js":
                fence = "excel"
        elif fence in have:
            line = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", raw)
            line = re.sub(r"https?://\S+", "", line)
            line = re.sub(r"^\s*(?:import|from|package|use|with) [^;]+", "", line)
            chunks = (
                [line]
                if in_code or path.startswith("spec/") or line.startswith("### ")
                else re.findall(r"`([^`]+)`", line)
            )
            for chunk in chunks:
                errors += chunk_faults(path, number, chunk, fence, have)
    return errors


def chunk_faults(
    path: str, number: int, chunk: str, fence: str, have: dict[str, set[str]]
) -> list[str]:
    """Use explicit namespace and comparison-column rules for mixed pages."""
    errors = []
    qualified = re.findall(
        r"\b(?:pyrmathczt|api|cztcgo|czt|Spectrum|ricemath\.czt)\.(\w+)\s*\(",
        chunk,
    )
    names = set(FAMILY.findall(chunk)) | set(qualified)
    for name in sorted(names):
        if namespace_only(path, chunk, name):
            continue
        language = fence
        if path == "docs/pages/functions.md" and name in {"dtft_band_real", "dtft_band_real_u"}:
            # These two sections explicitly describe binding-only real-input names.
            language = "c"
        if path == "go/README.md" and name in have["rust"]:
            language = "rust"
        if path == "docs/excel.md" and name.islower() and name in have["rust"]:
            language = "rust"
        if "CZT." + name in chunk:
            language = "excel"
        errors += unknown(path, number, name, language, have)
    return errors


def namespace_only(path: str, chunk: str, name: str) -> bool:
    """Exclude package and file names, without excluding callable members."""
    if name == "Czt" and "Math::RiceMath::Czt" in chunk:
        return True
    if path == "go/README.md" and chunk in {"czt", "cztcgo"}:
        return True
    return bool(
        re.search(
            rf"[\w/-]{re.escape(name)}|{re.escape(name)}[/.\-]|{re.escape(name)}::",
            chunk,
        )
    )


def unknown(
    path: str, number: int, name: str, language: str, have: dict[str, set[str]]
) -> list[str]:
    """Resolve an exact spelling in its language (Ada and Excel ignore case)."""
    if name == "createCzt":
        language = "js"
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
        for page, language in {
            **PAGES,
            **{f"{folder}/README.md": lang for folder, lang in FOLDERS.items()},
        }.items():
            sample = next((n for n in sorted(have[language]) if FAMILY.fullmatch(n)), None)
            assert sample is not None, (page, language)
            assert faults(page, f"`{sample}_not_an_export()`", have), page
            assert faults(page, "build-" + "host123", have), page
        assert faults("python/README.md", "`pyrmathczt.no_such_function()`", have)
        assert faults("wasm/js/README.md", "```js\napi.no_such_function()\n```", have)
        assert {"CztError", "CztApi", "Count", "createCzt", "czt"} <= have["js"]
        assert not faults("wasm/js/README.md", "`CztError`", have)
        assert not faults("wasm/js/README.md", "```js\napi.cztDirectF32()\n```", have)
        assert faults(
            "wasm/js/README.md", "```js\napi.cztDirectF32()\n```",
            have | {"js": have["js"] - {"cztDirectF32"}},
        )
        assert faults("wasm/js/README.md", "`CztError_not_an_export`", have)
        assert faults(
            "wasm/js/README.md", "`CztError`", have | {"js": have["js"] - {"CztError"}}
        )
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
