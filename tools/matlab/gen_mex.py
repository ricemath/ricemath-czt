"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Standard library only. Run from the repository root:
  python3 -I tools/matlab/gen_mex.py           write matlab/generated/
  python3 -I tools/matlab/gen_mex.py --check   fail with a diff when a file is stale
  python3 -I tools/matlab/gen_mex.py --list    print the bound functions
  python3 -I tools/matlab/gen_mex.py --list-skipped   print the functions left out
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_czt.h"
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice (MIT License)"
SCALARS = {"double", "float", "int32_t", "size_t"}
STRUCTS = {
    "rm_czt_complex64": ("re", "im"),
    "rm_czt_complex32": ("re", "im"),
    "rm_czt_variance64": ("re", "im", "cov"),
    "rm_czt_variance32": ("re", "im", "cov"),
}
KIND_NAMES = ["ok", "invalid_input", "length", "overflow", "null_pointer", "internal"]
UNITS = {"alpha": "radians", "start": "cycles per sample", "step": "cycles per sample"}
FUNC_RE = re.compile(r"/\*\s*(.*?)\s*\*/\s*(\w+)\s+(rm_czt_\w+)\(([^)]*)\);", re.DOTALL)
PARAM_RE = re.compile(r"^(?:const )?(\w+) (\*?)(\w+)$")


def parse_param(raw: str) -> tuple[str, bool, str]:
    """Return (C type, is pointer, name) of one parameter text."""
    match = PARAM_RE.match(" ".join(raw.split()))
    if match is None:
        message = f"cannot parse parameter: {raw}"
        raise SystemExit(message)
    return match.group(1), bool(match.group(2)), match.group(3)


def parse_header(text: str) -> list[tuple[str, str, list[tuple[str, bool, str]]]]:
    """Return a list of (comment, C name, parameters) for each function."""
    return [
        (" ".join(m.group(1).split()), m.group(3), [parse_param(p) for p in m.group(4).split(",")])
        for m in FUNC_RE.finditer(text)
    ]


def classify(params: list[tuple[str, bool, str]]) -> tuple[list, list, str | None]:
    """Return (inputs, outputs, reason). The reason is None when the function binds."""
    inputs: list[tuple[str, str]] = []
    outputs: list[tuple[str, str]] = []
    for i, (ctype, ptr, name) in enumerate(params):
        if name == "detail":
            continue
        following = params[i + 1][2] if i + 1 < len(params) else ""
        if ptr and (following in (f"{name}_len", "size", "len") or ctype == "char"):
            return [], [], f"buffer or slice argument {name}"
        if ptr and ctype in SCALARS:
            outputs.append((ctype, name))
        elif ptr:
            return [], [], f"pointer argument {name}"
        elif ctype in SCALARS:
            inputs.append((ctype, name))
        elif ctype in STRUCTS:
            inputs.extend((ctype, f"{name}_{field}") for field in STRUCTS[ctype])
        else:
            return [], [], f"type {ctype}"
    if not outputs:
        return [], [], "no scalar output"
    return inputs, outputs, None


def collect() -> tuple[dict, list[tuple[str, str]]]:
    """Return (bound, skipped): bound maps a base name to its exports."""
    bound: dict = {}
    skipped: list[tuple[str, str]] = []
    for comment, cname, params in parse_header(HEADER.read_text()):
        short = cname.removeprefix("rm_czt_")
        ins, outs, why = classify(params)
        if why:
            skipped.append((short, why))
            continue
        single = short.endswith("_f32")
        base = short.removesuffix("_f32")
        entry = bound.setdefault(base, {"doc": comment, "f64": None, "f32": None})
        entry["f32" if single else "f64"] = (cname, params, ins, outs)
    return bound, skipped


def make_caller(cname: str, params: list[tuple[str, bool, str]], outs: list) -> str:
    """Return the C text of one generated caller."""
    lines = [
        f"static int call_{cname[7:]}(const double *in, double *out, rm_czt_detail *detail)",
        "{",
    ]
    args: list[str] = []
    k = 0
    for ctype, ptr, name in params:
        if name == "detail":
            args.append("detail")
        elif ptr:
            args.append(f"&o_{name}")
            lines.append(f"    {ctype} o_{name} = 0;")
        elif ctype in STRUCTS:
            ftype = "float" if ctype.endswith("32") else "double"
            vals = [f"({ftype})(in[{k + j}])" for j in range(len(STRUCTS[ctype]))]
            k += len(vals)
            lines.append(f"    {ctype} v_{name} = {{{', '.join(vals)}}};")
            args.append(f"v_{name}")
        else:
            args.append(f"({ctype})(in[{k}])")
            k += 1
    lines.append(f"    const int32_t status = {cname}({', '.join(args)});")
    lines.append("    if (status == RM_CZT_STATUS_OK) {")
    lines.extend(f"        out[{j}] = (double)o_{name};" for j, (_, name) in enumerate(outs))
    lines.extend(["    }", "    return (int)status;", "}"])
    return "\n".join(lines)


def version() -> str:
    """Return the version of Cargo.toml."""
    for line in (ROOT / "Cargo.toml").read_text().splitlines():
        match = re.match(r'^version\s*=\s*"([^"]+)"', line)
        if match:
            return match.group(1)
    message = "no version in Cargo.toml"
    raise SystemExit(message)


def make_table(bound: dict) -> str:
    """Return the text of the gateway table header."""
    out = [
        "/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_czt.h. Do not edit. */",
        "#ifndef RICEMATH_CZT_MEX_TABLE_H",
        "#define RICEMATH_CZT_MEX_TABLE_H",
        "",
        '#include "ricemath_czt.h"',
        "",
        f'#define RM_MEX_VERSION "{version()}"',
        "",
    ]
    names = ", ".join(f'"{n}"' for n in KIND_NAMES)
    out.extend([f"static const char *const rm_kind_names[] = {{{names}}};", ""])
    rows = []
    for base in sorted(bound):
        for key in ("f64", "f32"):
            ex = bound[base][key]
            if ex is None:
                continue
            out.extend([make_caller(ex[0], ex[1], ex[3]), ""])
            rows.append(
                f'    {{"{base}", {int(key == "f32")}, {len(ex[2])}, {len(ex[3])}, '
                f"call_{ex[0][7:]}}},"
            )
    out.extend(
        [
            "typedef int (*rm_caller)(const double *in, double *out, rm_czt_detail *detail);",
            "",
            "typedef struct rm_entry {",
            "    const char *name;",
            "    int single;",
            "    int n_in;",
            "    int n_out;",
            "    rm_caller call;",
            "} rm_entry;",
            "",
            "static const rm_entry rm_table[] = {",
            *rows,
            "};",
            "",
            "#endif /* RICEMATH_CZT_MEX_TABLE_H */",
            "",
        ]
    )
    return "\n".join(out)


def make_wrapper(base: str, entry: dict) -> str:
    """Return the text of one wrapper file."""
    ex = entry["f64"] or entry["f32"]
    in_names = [n for _, n in ex[2]]
    out_names = [n for _, n in ex[3]]
    outs = ", ".join(out_names)
    head = f"[{outs}]" if len(out_names) > 1 else outs
    ins = ", ".join(in_names)
    lines = [
        f"function {head} = {base}({ins})",
        f"% {base.upper()}  {entry['doc']}",
        "%",
        f"%   {head} = ricemath.czt.{base}({ins})",
        "%",
        "%   Inputs: real arrays, broadcast; the shape of the input is kept.",
        "%   A single input calls the f32 export and gives single.",
    ]
    lines.extend(f"%     {n}  real array ({UNITS.get(n, 'as in the C library')})" for n in in_names)
    lines.extend(f"%     {n}  real array result" for n in out_names)
    lines.extend(
        [
            "%",
            "%   Errors: ricemath:czt:<kind name> with the detail text of the C library.",
            "%",
            f"%   {COPYRIGHT}",
            f"  [{outs}] = ricemath_czt_call('{base}', {ins});",
            "end",
            "",
        ]
    )
    return "\n".join(lines)


def make_version() -> str:
    """Return the text of the version wrapper."""
    return "\n".join(
        [
            "function v = version()",
            "% VERSION  The version of the ricemath czt library.",
            "%",
            "%   v = ricemath.czt.version()",
            "%",
            f"%   {COPYRIGHT}",
            "  v = ricemath_czt_call('version');",
            "end",
            "",
        ]
    )


def expected_files() -> dict[str, str]:
    """Return the text of every generated file, by path under matlab/generated."""
    bound, _ = collect()
    files = {
        "ricemath_czt_mex_table.h": make_table(bound),
        "miss_hit.cfg": "enable: false\n",
        "+ricemath/+czt/version.m": make_version(),
    }
    for base, entry in bound.items():
        files[f"+ricemath/+czt/{base}.m"] = make_wrapper(base, entry)
    return files


def present_files() -> dict[str, Path]:
    """Return the generated files that exist."""
    return {str(p.relative_to(OUT)): p for p in OUT.rglob("*") if p.is_file()}


def check() -> int:
    """Print a diff for each stale file; return 1 when one is stale."""
    want, have = expected_files(), present_files()
    bad = False
    for rel in sorted(set(want) | set(have)):
        old = have[rel].read_text() if rel in have else ""
        new = want.get(rel, "")
        if rel not in want or old != new:
            bad = True
            diff = difflib.unified_diff(
                old.splitlines(), new.splitlines(), f"a/{rel}", f"b/{rel}", lineterm=""
            )
            print("\n".join(diff) or f"stale file: {rel}")
    if bad:
        print("matlab/generated/ is stale: run python3 -I tools/matlab/gen_mex.py")
        return 1
    return 0


def write() -> int:
    """Write every generated file and remove the others."""
    want = expected_files()
    for rel, path in present_files().items():
        if rel not in want:
            path.unlink()
    for rel, text in want.items():
        path = OUT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


def main(argv: list[str]) -> int:
    """Run the command that argv names."""
    bound, skipped = collect()
    if "--check" in argv:
        return check()
    if "--list" in argv:
        print("\n".join(sorted(bound)))
        return 0
    if "--list-skipped" in argv:
        print("\n".join(f"{name}: {why}" for name, why in skipped))
        return 0
    return write()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
