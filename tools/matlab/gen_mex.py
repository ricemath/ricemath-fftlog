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
            if slice_spec(params) is None:
                skipped.append(short)
            continue
        variant = "f32" if short.endswith("_f32") else "f64"
        base = short[:-4] if variant == "f32" else short
        bound.setdefault(base, {})[variant] = (cname, result[0], result[1])
    return bound, sorted(skipped)


def sliced_functions() -> dict[str, dict[str, tuple[str, list[Param]]]]:
    """Return name -> {variant: (C name, params)} of the slice and buffer functions."""
    found = {}
    for cname, params in parse_header():
        if classify(params) is not None or slice_spec(params) is None:
            continue
        short = cname[len(PREFIX):]
        variant = "f32" if short.endswith("_f32") else "f64"
        base = short[:-4] if variant == "f32" else short
        found.setdefault(base, {})[variant] = (cname, params)
    return found


ROLES = {
    "a": "a",
    "std_dev": "s",
    "out": "out",
    "out_std": "out2",
    "scratch": "scr",
    "work": "work",
}
BUFFER_TYPES = ("double", "float", "rm_fftlog_complex", "rm_fftlog_complex_f32")


def slice_spec(params: list[Param]) -> dict | None:
    """Return the roles of a slice function (None when the shape is unknown).

    "args" lists the C arguments in order as "role:ctype"; a scalar has the
    role "sc<index>". The roles are a, s (input slices), out, out2, scr and
    work (buffers).
    """
    if not params or params[-1][1] != "detail":
        return None
    body = params[:-1]
    spec = {"scalars": [], "out": None, "out2": None, "args": []}
    index = 0
    while index < len(body):
        ctype, name, pointer, const = body[index]
        if not pointer:
            if ctype not in SCALARS or SCALARS[ctype] == "z":
                return None
            spec["args"].append(f"x{len(spec['scalars'])}:{ctype}")
            spec["scalars"].append((name, ctype))
            index += 1
            continue
        length = body[index + 1] if index + 1 < len(body) else None
        if length is None or length[1] != name + "_len" or length[0] != "size_t":
            return None
        role = ROLES.get(name)
        if role is None or ctype not in BUFFER_TYPES or const != (role in ("a", "s")):
            return None
        spec["args"].append(f"{role}:{ctype}")
        if role in ("out", "out2"):
            spec[role] = ctype
        index += 2
    return spec if spec["out"] is not None else None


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
        lines.extend(
            (f"    out[0] = {cast}res.re;", f"    out[1] = {cast}res.im;")
        )
    else:
        lines.append(f"    out[0] = {cast}res;")
    lines.append("    return status;")
    body = "\n".join(lines)
    sig = f"static int32_t rm_mex_{base}_{variant}"
    sig += "(const double *in, double *out, rm_fftlog_detail *detail)"
    return f"{sig}\n{{\n{body}\n}}\n"


def slice_spec_of(params: list[Param]) -> dict:
    """Return the slice spec of a function known to be a slice form."""
    spec = slice_spec(params)
    assert spec is not None
    return spec


def slice_adapter(base: str, variant: str, cname: str, params: list[Param]) -> str:
    """Return the C source of one slice adapter (arguments come from rm_mex_ctx)."""
    spec = slice_spec_of(params)
    call = []
    scalar = 0
    for item in spec["args"]:
        role, ctype = item.split(":")
        if role.startswith("x"):
            call.append(f"({ctype})c->sc[{scalar}]")
            scalar += 1
            continue
        const = "const " if role in ("a", "s") else ""
        call.extend((f"({const}{ctype} *)c->{role}", f"c->{role}_len"))
    call.append("detail")
    sig = (
        f"static int32_t rm_mex_slice_{base}_{variant}"
        "(const rm_mex_ctx *c, rm_fftlog_detail *detail)"
    )
    return f"{sig}\n{{\n    return {cname}({', '.join(call)});\n}}\n"


def slice_kinds(base: str, spec: dict) -> str:
    """Return the kind letters of the MATLAB arguments of a slice function."""
    kinds = "f" if base == "hankel_ogata" else ""
    for item in spec["args"]:
        role, ctype = item.split(":")
        if role.startswith("x"):
            kinds += SCALARS[ctype]
        elif role in ("a", "s") and not (base == "hankel_ogata" and role == "a"):
            kinds += "w" if SCALARS[ctype] == "z" else "v"
    return kinds + ("n" if base == "log_grid" else "")


def slice_rule(base: str) -> tuple[str, int]:
    """Return the length rule letter and the scalar index of a slice function."""
    rules = {
        "log_grid": ("s", 2),
        "coefficients": ("h", 2),
        "hankel_ogata_nodes": ("s", 2),
        "hankel_ogata": ("k", 0),
    }
    return rules.get(base, ("a", 0))


def slice_scratch(base: str, spec: dict) -> int:
    """Return the scratch rule number of a slice function."""
    if not any(item.startswith(("scr:", "work:")) for item in spec["args"]):
        return 0
    if base == "coefficients":
        return 5
    if base in ("mellin", "inverse_mellin"):
        return 3
    if base == "mellin_u":
        return 4
    if base.endswith("_u"):
        return 2
    return 1


def slice_row(base: str, forms: dict[str, tuple[str, list[Param]]]) -> str:
    """Return the table row of one slice function."""
    spec = slice_spec_of(forms["f64"][1])
    out_kind = "z" if SCALARS[spec["out"]] == "z" else "r"
    out2 = "r" if spec["out2"] else "-"
    rule, index = slice_rule(base)
    mult = 3 if base == "mellin_u" else 1
    f32 = f"rm_mex_slice_{base}_f32" if "f32" in forms else "NULL"
    kinds = slice_kinds(base, spec)
    scratch = slice_scratch(base, spec)
    return (
        f"    {{\"{base}\", \"{kinds}\", '{out_kind}', '{out2}', '{rule}', {index}U, {scratch}, "
        f"{mult}U, rm_mex_slice_{base}_f64, {f32}}},"
    )


def slice_table() -> list[str]:
    """Return the lines of the adapters and the table of the slice functions."""
    found = sliced_functions()
    parts = []
    for base in sorted(found):
        parts.extend(
            slice_adapter(base, variant, *found[base][variant])
            for variant in ("f64", "f32")
            if variant in found[base]
        )
    parts.append("static const rm_mex_slice_entry rm_mex_slice_table[] = {")
    parts.extend(slice_row(base, found[base]) for base in sorted(found))
    parts.extend(("};", f"#define RM_MEX_SLICE_COUNT {len(found)}U"))
    return parts


def slice_names(base: str, spec: dict) -> tuple[list[str], list[str]]:
    """Return the MATLAB argument names and their description texts."""
    names = []
    texts = []
    for item in spec["args"]:
        role, ctype = item.split(":")
        if role.startswith("x"):
            pname = spec["scalars"][int(role[1:])][0]
            names.append(pname)
            texts.append(f"{KIND_TEXT[SCALARS[ctype]]}; {UNITS.get(pname, 'dimensionless')}")
        elif role in ("a", "s"):
            names.append("a" if role == "a" else "std_dev")
            kind = "complex" if SCALARS[ctype] == "z" else "real"
            texts.append(kind + " vector; sample units")
    if base == "log_grid":
        names.append("n")
        texts.append("non-negative integer count; number of points")
    if base == "hankel_ogata":
        names = ["f", *names[1:]]
        texts = ["function handle; f(x) gives a real scalar", *texts[1:]]
    return names, texts


CALLBACK_BODY = [
    "  ricemath_fftlog_guard('clear');",
    "  guarded = @(x) ricemath_fftlog_guard('call', f, x);",
    "  try",
    "    [varargout{1:max(nargout, 1)}] = ...",
    "        ricemath_fftlog_call('hankel_ogata', guarded, nu, k, n, h);",
    "  catch err",
    "    saved = ricemath_fftlog_guard('take');",
    "    if ! isempty(saved)",
    "      rethrow(saved);",
    "    end",
    "    rethrow(err);",
    "  end",
    "  saved = ricemath_fftlog_guard('take');",
    "  if ! isempty(saved)",
    "    rethrow(saved);",
    "  end",
    "end",
]


def slice_wrapper(base: str, forms: dict[str, tuple[str, list[Param]]]) -> str:
    """Return the MATLAB wrapper source of one slice function."""
    spec = slice_spec_of(forms["f64"][1])
    names, texts = slice_names(base, spec)
    two = spec["out2"] is not None
    outs = "[out, out_std]" if two else "out"
    sig = ", ".join(names)
    lines = [
        f"function varargout = {base}({sig})",
        f"% {base.upper()}  C library function rm_fftlog_{base} with caller buffers.",
        "%",
        "% Usage:",
        f"%   {outs} = ricemath.fftlog.{base}({sig})",
        *([] if two else [f"%   [out, err] = ricemath.fftlog.{base}({sig})"]),
        "%",
        "% Inputs:",
    ]
    lines.extend(f"%   {n}  {t}" for n, t in zip(names, texts, strict=True))
    lines.extend(
        (
            "% A single input calls the single-precision export and gives single.",
            "%",
            "% Outputs: column vectors; the buffer sizes follow docs/c-api.md.",
            "%",
            "% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of",
            "% invalid, length, overflow, null, internal, and the detail text.",
            "% With one more output than the results, a C status does not throw: the results",
            "% are [] and err holds status, kind_name, message and the detail fields.",
            "%",
            COPYRIGHT,
            "",
        )
    )
    if base == "hankel_ogata":
        lines.extend(CALLBACK_BODY)
    else:
        args = ", ".join([f"'{base}'", *names])
        lines.extend((f"  [varargout{{1:max(nargout, 1)}}] = ricemath_fftlog_call({args});", "end"))
    return "\n".join(lines) + "\n"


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
        "#define RM_MEX_MAX_SCALARS 8U",
        "typedef struct {",
        "    const void *a;",
        "    size_t a_len;",
        "    const void *s;",
        "    size_t s_len;",
        "    double sc[RM_MEX_MAX_SCALARS];",
        "    void *out;",
        "    size_t out_len;",
        "    void *out2;",
        "    size_t out2_len;",
        "    void *scr;",
        "    size_t scr_len;",
        "    void *work;",
        "    size_t work_len;",
        "} rm_mex_ctx;",
        "typedef int32_t (*rm_mex_slice_fn)(const rm_mex_ctx *c, rm_fftlog_detail *detail);",
        "/* Kinds: v real vector, w complex vector, f function, r real, n count, i integer.",
        " * Length rules: a input length, s scalar index, h n/2+1, k two.",
        " * Scratch: 0 none, 1 fht, 2 fht_u, 3 mellin, 4 mellin_u, 5 coefficients. */",
        "typedef struct {",
        "    const char *name;",
        "    const char *in_kinds;",
        "    char out_kind;",
        "    char out2_kind;",
        "    char rule;",
        "    unsigned index;",
        "    int scratch;",
        "    unsigned out2_mult;",
        "    rm_mex_slice_fn f64;",
        "    rm_mex_slice_fn f32;",
        "} rm_mex_slice_entry;",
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
    parts.extend(("};", f"#define RM_MEX_COUNT {len(bound)}U"))
    parts.extend(slice_table())
    parts.append("#endif")
    return "\n".join(parts) + "\n"


def wrapper(base: str, entry: Entry) -> str:
    """Return the MATLAB wrapper source of one function."""
    _cname, ins, out_type = entry
    names = [n for _c, n, _p, _k in ins]
    sig = ", ".join(names)
    lines = [
        f"function varargout = {base}({sig})",
        f"% {base.upper()}  C library function rm_fftlog_{base} and its single form.",
        "%",
        "% Usage:",
        f"%   out = ricemath.fftlog.{base}({sig})",
        f"%   [out, err] = ricemath.fftlog.{base}({sig})",
        "%",
        "% Inputs (arrays; a scalar is broadcast; the input shape is kept):",
    ]
    for ctype, pname, _p, _k in ins:
        extra = UNITS.get(pname, "dimensionless")
        lines.append(f"%   {pname}  {KIND_TEXT[SCALARS[ctype]]}; {extra}")
    args = ", ".join([f"'{base}'", *names])
    lines.extend(
        (
            "% A single input calls the single-precision export and gives single.",
            "%",
            f"% Output: out, {KIND_TEXT[SCALARS[out_type]]}, same shape as the inputs.",
            "%",
            "% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of",
            "% invalid, length, overflow, null, internal, and the detail text.",
            "% With one more output than the results, a C status does not throw: the results",
            "% are [] and err holds status, kind_name, message and the detail fields.",
            "%",
            COPYRIGHT,
            "",
            f"  [varargout{{1:max(nargout, 1)}}] = ricemath_fftlog_call({args});",
            "end",
        )
    )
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
    for base, forms in sliced_functions().items():
        files[PKG / f"{base}.m"] = slice_wrapper(base, forms)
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
        print("\n".join(sorted([*bound, *sliced_functions()])))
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
