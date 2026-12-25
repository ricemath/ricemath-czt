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
SPECIAL = {"status_message"}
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


COMPLEX_TYPES = ("rm_czt_complex64", "rm_czt_complex32")
REAL_TYPES = ("double", "float")


def slice_role(ctype: str, name: str) -> tuple[str, str] | None:
    """Return (role, kind letter) of a slice pointer, or None when it cannot bind."""
    is_complex = ctype in COMPLEX_TYPES
    if name == "scratch":
        return ("scratch", "") if is_complex else None
    if name == "variance":
        return ("out", "V")
    if not (is_complex or ctype in REAL_TYPES):
        return None
    if name == "out":
        return ("out", "C" if is_complex else "R")
    return ("in", "c" if is_complex else "r")


def classify_slices(params: list[tuple[str, bool, str]]) -> dict | None:
    """Return the slice form of a function (or None): wrapper arguments, outputs, scratch flag."""
    args: list[tuple[str, str]] = []
    outs: list[tuple[str, str]] = []
    scratch = False
    for i, (ctype, ptr, name) in enumerate(params):
        if name == "detail" or (name.endswith("_len") and name != "out_len"):
            continue
        following = params[i + 1][2] if i + 1 < len(params) else ""
        if ptr:
            role = slice_role(ctype, name) if following == f"{name}_len" else None
            if role is None:
                return None
            scratch = scratch or role[0] == "scratch"
            if role[0] == "out":
                outs.append((role[1], name))
            elif role[0] == "in":
                args.append((role[1], name))
        elif ctype in SCALARS:
            args.append(("s", name))
        elif ctype in STRUCTS:
            args.extend(("s", f"{name}_{field}") for field in STRUCTS[ctype][:2])
        else:
            return None
    return {"args": args, "outs": outs, "scratch": scratch} if outs else None


def collect() -> tuple[dict, list[tuple[str, str]], dict]:
    """Return (bound, skipped, sliced): each maps a base name to its exports."""
    bound: dict = {}
    sliced: dict = {}
    skipped: list[tuple[str, str]] = []
    for comment, cname, params in parse_header(HEADER.read_text()):
        short = cname.removeprefix("rm_czt_")
        if short in SPECIAL:
            continue
        ins, outs, why = classify(params)
        if why and why.startswith("buffer or slice"):
            form = classify_slices(params)
            if form is not None:
                single = short.endswith("_f32")
                entry = sliced.setdefault(
                    short.removesuffix("_f32"), {"doc": comment, "f64": None, "f32": None}
                )
                entry["f32" if single else "f64"] = (cname, params, form)
                continue
        if why:
            skipped.append((short, why))
            continue
        single = short.endswith("_f32")
        base = short.removesuffix("_f32")
        entry = bound.setdefault(base, {"doc": comment, "f64": None, "f32": None})
        entry["f32" if single else "f64"] = (cname, params, ins, outs)
    return bound, skipped, sliced


def scaller_arg(param: tuple[str, bool, str], k: int, n_in: int) -> tuple[str, str, int, int]:
    """Return (argument text, extra declaration, new k, new n_in) of one slice caller argument."""
    ctype, ptr, name = param
    fixed = {
        "detail": "c->detail",
        "scratch": "c->scratch",
        "out": "c->out[0]",
        "variance": "c->out[1]",
        "scratch_len": "c->scratch_len",
        "out_len": "c->out_len",
        "variance_len": "c->out_len",
    }
    if name in fixed:
        return fixed[name], "", k, n_in
    if ptr:
        return f"c->in[{n_in}]", "", k, n_in + 1
    if name.endswith("_len"):
        return f"c->in_len[{n_in - 1}]", "", k, n_in
    if ctype in STRUCTS:
        ftype = "float" if ctype.endswith("32") else "double"
        decl = f"    const {ctype} v_{name} = {{({ftype})c->sc[{k}], ({ftype})c->sc[{k + 1}]}};"
        return f"v_{name}", decl, k + 2, n_in
    casts = {"size_t": f"rm_size(c->sc[{k}])", "int32_t": f"(c->sc[{k}] != 0.0) ? 1 : 0"}
    return casts.get(ctype, f"({ctype})c->sc[{k}]"), "", k + 1, n_in


def make_scaller(cname: str, params: list[tuple[str, bool, str]]) -> str:
    """Return the C text of one generated slice caller."""
    lines = [f"static int call_{cname[7:]}(const rm_call *c)", "{"]
    args: list[str] = []
    k = 0
    n_in = 0
    for param in params:
        arg, decl, k, n_in = scaller_arg(param, k, n_in)
        args.append(arg)
        if decl:
            lines.append(decl)
    lines.extend((f"    return (int){cname}({', '.join(args)});", "}"))
    return "\n".join(lines)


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


def make_table(bound: dict, sliced: dict) -> str:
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
        "typedef struct rm_call {",
        "    const void *in[3];",
        "    size_t in_len[3];",
        "    double sc[8];",
        "    void *out[2];",
        "    size_t out_len;",
        "    void *scratch;",
        "    size_t scratch_len;",
        "    rm_czt_detail *detail;",
        "} rm_call;",
        "",
        "/* A size from a double: the largest size_t when the value is not a whole count. */",
        "static size_t rm_size(double v)",
        "{",
        "    const int whole = v >= 0.0 && v < 4503599627370496.0 && (double)(size_t)v == v;",
        "    return whole ? (size_t)v : (size_t)-1;",
        "}",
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
            *slice_parts(sliced),
            "#endif /* RICEMATH_CZT_MEX_TABLE_H */",
            "",
        ]
    )
    return "\n".join(out)


def slice_parts(sliced: dict) -> list[str]:
    """Return the lines of the slice callers and the slice table."""
    callers: list[str] = []
    rows: list[str] = []
    for base in sorted(sliced):
        for key in ("f64", "f32"):
            ex = sliced[base][key]
            if ex is None:
                continue
            form = ex[2]
            kinds = "".join(k for k, _ in form["args"])
            outs = "".join(k for k, _ in form["outs"])
            scalars = [n for k, n in form["args"] if k == "s"]
            callers.extend([make_scaller(ex[0], ex[1]), ""])
            rows.append(
                f'    {{"{base}", {int(key == "f32")}, {len(form["args"])}, "{kinds}", "{outs}", '
                f"{scalars.index('out_len')}, {int(form['scratch'])}, call_{ex[0][7:]}}},"
            )
    return [
        *callers,
        "typedef int (*rm_scaller)(const rm_call *c);",
        "",
        "typedef struct rm_sentry {",
        "    const char *name;",
        "    int single;",
        "    int n_args;",
        "    const char *kinds;",
        "    const char *outs;",
        "    int out_len_at;",
        "    int scratch;",
        "    rm_scaller call;",
        "} rm_sentry;",
        "",
        "static const rm_sentry rm_stable[] = {",
        *rows,
        "};",
        "",
    ]


def make_swrapper(base: str, entry: dict) -> str:
    """Return the text of one slice wrapper file."""
    form = (entry["f64"] or entry["f32"])[2]
    in_names = [n for _, n in form["args"]]
    out_names = [n for _, n in form["outs"]]
    head = f"[{', '.join(out_names)}]" if len(out_names) > 1 else out_names[0]
    ins = ", ".join(in_names)
    lines = [
        f"function varargout = {base}({ins})",
        f"% {base.upper()}  {entry['doc']}",
        "%",
        f"%   {head} = ricemath.czt.{base}({ins})",
        (
            f"%   [{', '.join(out_names)}, err] = ricemath.czt.{base}({ins})"
            "  (err form: no throw on a C status)"
        ),
        "%",
        "%   A slice argument is a real vector (a complex slice may be complex); it can be empty",
        "%   where the C library allows an empty slice. Scalar arguments are real numbers.",
        "%   out_len is the count of output items. The result is a column vector",
        "%   (variance: out_len rows, columns re, im, cov). The scratch space is sized here",
        "%   from the length rule of the C library. A single input calls the f32 export.",
    ]
    lines.extend(f"%     {n}  {'vector' if k != 's' else 'real number'}" for k, n in form["args"])
    lines.extend(
        [
            "%",
            "%   Errors: ricemath:czt:<kind name> with the detail text of the C library.",
            "%",
            f"%   {COPYRIGHT}",
            f"  [varargout{{1:max(nargout, 1)}}] = ricemath_czt_call('{base}', {ins});",
            "end",
            "",
        ]
    )
    return "\n".join(lines)


def make_status_message() -> str:
    """Return the text of the status message wrapper."""
    return "\n".join(
        [
            "function text = status_message(status)",
            "% STATUS_MESSAGE  The short text that the C library gives for a status number.",
            "%",
            "%   text = ricemath.czt.status_message(status)",
            "%",
            f"%   {COPYRIGHT}",
            "  text = ricemath_czt_call('status_message', status);",
            "end",
            "",
        ]
    )


def make_wrapper(base: str, entry: dict) -> str:
    """Return the text of one wrapper file."""
    ex = entry["f64"] or entry["f32"]
    in_names = [n for _, n in ex[2]]
    out_names = [n for _, n in ex[3]]
    outs = ", ".join(out_names)
    head = f"[{outs}]" if len(out_names) > 1 else outs
    ins = ", ".join(in_names)
    lines = [
        f"function varargout = {base}({ins})",
        f"% {base.upper()}  {entry['doc']}",
        "%",
        f"%   {head} = ricemath.czt.{base}({ins})",
        f"%   [{outs}, err] = ricemath.czt.{base}({ins})  (err form: no throw on a C status)",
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
            f"  [varargout{{1:max(nargout, 1)}}] = ricemath_czt_call('{base}', {ins});",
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
    bound, _, sliced = collect()
    files = {
        "ricemath_czt_mex_table.h": make_table(bound, sliced),
        "+ricemath/+czt/status_message.m": make_status_message(),
        "miss_hit.cfg": "enable: false\n",
        "+ricemath/+czt/version.m": make_version(),
    }
    for base, entry in bound.items():
        files[f"+ricemath/+czt/{base}.m"] = make_wrapper(base, entry)
    for base, entry in sliced.items():
        files[f"+ricemath/+czt/{base}.m"] = make_swrapper(base, entry)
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
    bound, skipped, sliced = collect()
    if "--check" in argv:
        return check()
    if "--list" in argv:
        print("\n".join(sorted(set(bound) | set(sliced))))
        return 0
    if "--list-skipped" in argv:
        if skipped:
            print("\n".join(f"{name}: {why}" for name, why in skipped))
        return 0
    return write()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
