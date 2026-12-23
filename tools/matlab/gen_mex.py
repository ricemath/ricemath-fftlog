"""Generate the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]

With no option the files under matlab/generated/ are written. --check
regenerates in memory and fails with a diff when a file is changed or stale.
"""

import difflib
import re
import sys
from pathlib import Path

Param = tuple[str, str, bool, bool]
Entry = tuple[str, list[Param], str]

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_fftlog.h"
CARGO = ROOT / "Cargo.toml"
OUT = ROOT / "matlab" / "generated"
PKG = OUT / "+ricemath" / "+fftlog"
PREFIX = "rm_fftlog_"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice"

# C type of an argument -> kind letter used by the gateway
SCALARS = {
    "double": "r",
    "float": "r",
    "size_t": "n",
    "int32_t": "i",
    "rm_fftlog_complex": "z",
    "rm_fftlog_complex_f32": "z",
}
KIND_TEXT = {
    "r": "real",
    "n": "non-negative integer count",
    "i": "integer",
    "z": "complex",
}
UNITS = {
    "mu": "order of the transform, dimensionless",
    "bias": "power-law bias, dimensionless",
    "dln": "step of the logarithmic grid, dimensionless",
    "initial": "start value of the offset, dimensionless",
    "offset": "grid offset, dimensionless",
    "center": "grid centre, same unit as the grid",
    "n": "number of points",
    "c": "real part of the Mellin exponent, dimensionless",
}
FUNC = re.compile(r"^int32_t (rm_fftlog_\w+)\((.*)\);$")


def parse_header() -> list[tuple[str, list[Param]]]:
    """Return a list of (C name, [(ctype, parameter name, is pointer, is const)])."""
    funcs = []
    for line in HEADER.read_text(encoding="utf-8").splitlines():
        match = FUNC.match(line)
        if not match:
            continue
        params = []
        for raw in match.group(2).split(", "):
            const = raw.startswith("const ")
            text = raw.removeprefix("const ")
            pointer = " * " in text
            ctype, pname = text.replace(" * ", " ").rsplit(" ", 1)
            params.append((ctype, pname, pointer, const))
        funcs.append((match.group(1), params))
    return funcs


def classify(params: list[Param]) -> tuple[list[Param], str] | None:
    """Return (in params, out ctype) when the function is bound, else None."""
    if len(params) < 2 or params[-1][1] != "detail" or params[-2][1] != "out":
        return None
    if not params[-2][2] or params[-2][3] or params[-2][0] not in SCALARS:
        return None
    ins = params[:-2]
    for ctype, _name, pointer, _const in ins:
        if pointer or ctype not in SCALARS:
            return None
    return ins, params[-2][0]


def bound_functions() -> tuple[dict[str, dict[str, Entry]], list[str]]:
    """Return (dict name -> {variant: (C name, ins, out type)}, skipped names)."""
    bound = {}
    skipped = []
    for cname, params in parse_header():
        short = cname[len(PREFIX):]
        result = classify(params)
        if result is None:
            skipped.append(short)
            continue
        variant = "f32" if short.endswith("_f32") else "f64"
        base = short[:-4] if variant == "f32" else short
        bound.setdefault(base, {})[variant] = (cname, result[0], result[1])
    return bound, sorted(skipped)


def kinds(ins: list[Param]) -> str:
    """Return the kind letters of the input parameters."""
    return "".join(SCALARS[c] for c, _n, _p, _c in ins)


def adapter(base: str, variant: str, entry: Entry) -> str:
    """Return the C source of one adapter function."""
    cname, ins, out_type = entry
    real = "float" if variant == "f32" else "double"
    lines = []
    args = []
    slot = 0
    for ctype, pname, _p, _c in ins:
        if SCALARS[ctype] == "z":
            re_part = f"({real})in[{slot}]"
            im_part = f"({real})in[{slot + 1}]"
            lines.append(f"    const {ctype} {pname} = {{{re_part}, {im_part}}};")
            args.append(pname)
            slot += 2
        else:
            args.append(f"in[{slot}]" if ctype == "double" else f"({ctype})in[{slot}]")
            slot += 1
    complex_out = SCALARS[out_type] == "z"
    lines.append(f"    {out_type} res = {{0}};" if complex_out else f"    {out_type} res = 0;")
    call = ", ".join([*args, "&res", "detail"])
    lines.append(f"    const int32_t status = {cname}({call});")
    cast = "" if out_type in ("double", "rm_fftlog_complex") else "(double)"
    if complex_out:
        lines.append(f"    out[0] = {cast}res.re;")
        lines.append(f"    out[1] = {cast}res.im;")
    else:
        lines.append(f"    out[0] = {cast}res;")
    lines.append("    return status;")
    body = "\n".join(lines)
    sig = f"static int32_t rm_mex_{base}_{variant}"
    sig += "(const double *in, double *out, rm_fftlog_detail *detail)"
    return f"{sig}\n{{\n{body}\n}}\n"


def table_header(bound: dict[str, dict[str, Entry]], version: str) -> str:
    """Return the gateway table header text."""
    parts = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_FFTLOG_MEX_TABLE_H",
        "#define RICEMATH_FFTLOG_MEX_TABLE_H",
        '#include "ricemath_fftlog.h"',
        f'#define RM_MEX_VERSION "{version}"',
        "typedef int32_t (*rm_mex_fn)(const double *in, double *out, rm_fftlog_detail *detail);",
        "typedef struct {",
        "    const char *name;",
        "    const char *in_kinds;",
        "    char out_kind;",
        "    rm_mex_fn f64;",
        "    rm_mex_fn f32;",
        "} rm_mex_entry;",
        "",
    ]
    for base in sorted(bound):
        parts.extend(adapter(base, v, bound[base][v]) for v in ("f64", "f32"))
    parts.append("static const rm_mex_entry rm_mex_table[] = {")
    for base in sorted(bound):
        f64 = bound[base]["f64"]
        parts.append(
            f'    {{"{base}", "{kinds(f64[1])}", \'{SCALARS[f64[2]]}\', '
            f"rm_mex_{base}_f64, rm_mex_{base}_f32}},"
        )
    parts.append("};")
    parts.append(f"#define RM_MEX_COUNT {len(bound)}U")
    parts.append("#endif")
    return "\n".join(parts) + "\n"


def wrapper(base: str, entry: Entry) -> str:
    """Return the MATLAB wrapper source of one function."""
    _cname, ins, out_type = entry
    names = [n for _c, n, _p, _k in ins]
    sig = ", ".join(names)
    lines = [
        f"function out = {base}({sig})",
        f"% {base.upper()}  C library function rm_fftlog_{base} and its single form.",
        "%",
        "% Usage:",
        f"%   out = ricemath.fftlog.{base}({sig})",
        "%",
        "% Inputs (arrays; a scalar is broadcast; the input shape is kept):",
    ]
    for ctype, pname, _p, _k in ins:
        extra = UNITS.get(pname, "dimensionless")
        lines.append(f"%   {pname}  {KIND_TEXT[SCALARS[ctype]]}; {extra}")
    lines.append("% A single input calls the single-precision export and gives single.")
    lines.append("%")
    lines.append(f"% Output: out, {KIND_TEXT[SCALARS[out_type]]}, same shape as the inputs.")
    lines.append("%")
    lines.append("% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of")
    lines.append("% invalid, length, overflow, null, internal, and the detail text.")
    lines.append("%")
    lines.append(COPYRIGHT)
    lines.append("")
    args = ", ".join([f"'{base}'", *names])
    lines.append(f"  out = ricemath_fftlog_call({args});")
    lines.append("end")
    return "\n".join(lines) + "\n"


def version_wrapper() -> str:
    """Return the MATLAB source of the version wrapper."""
    lines = [
        "function v = version()",
        "% VERSION  Version of the ricemath.fftlog crate.",
        "%",
        "% Usage:",
        "%   v = ricemath.fftlog.version()",
        "%",
        "% Output: v, char row vector, the version of Cargo.toml.",
        "%",
        COPYRIGHT,
        "",
        "  v = ricemath_fftlog_call('version');",
        "end",
        "",
    ]
    return "\n".join(lines)


def crate_version() -> str:
    """Return the crate version of Cargo.toml."""
    match = re.search(r'^version = "([^"]*)"', CARGO.read_text(encoding="utf-8"), re.MULTILINE)
    if match is None:
        message = "no version in Cargo.toml"
        raise SystemExit(message)
    return match.group(1)


def generate() -> dict[Path, str]:
    """Return every generated file with its text."""
    bound, _skipped = bound_functions()
    files = {
        OUT / "ricemath_fftlog_mex_table.h": table_header(bound, crate_version()),
        OUT / "miss_hit.cfg": "enable: false\n",
        PKG / "version.m": version_wrapper(),
    }
    for base in bound:
        files[PKG / f"{base}.m"] = wrapper(base, bound[base]["f64"])
    return files


def check(files: dict[Path, str]) -> bool:
    """Print a diff for each changed or stale file; return True when none."""
    ok = True
    for path, text in sorted(files.items()):
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old != text:
            ok = False
            diff = difflib.unified_diff(
                old.splitlines(), text.splitlines(), str(path), "generated", lineterm=""
            )
            print("\n".join(diff))
    for path in sorted(PKG.glob("*.m")) if PKG.exists() else []:
        if path not in files:
            ok = False
            print(f"stale file: {path}")
    return ok


def main(argv: list[str]) -> int:
    """Run the command line."""
    bound, skipped = bound_functions()
    if "--list" in argv:
        print("\n".join(sorted(bound)))
        return 0
    if "--list-skipped" in argv:
        print("\n".join(skipped))
        return 0
    files = generate()
    if "--check" in argv:
        if check(files):
            print("generated files match the C header")
            return 0
        print("FAILED: run python3 tools/matlab/gen_mex.py")
        return 1
    PKG.mkdir(parents=True, exist_ok=True)
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
