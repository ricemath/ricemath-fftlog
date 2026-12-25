"""Check that each language folder has each function of the C header.

Standard library only. Run: python3 -I tools/check_language_functions.py [--self-test]
The names come from capi/include/*.h (never a fixed count). Each language folder is read as
source (not README files; the cobol folder is the only one where a README counts).
The exceptions are in docs/language-coverage.md (one table).
"""

import os
import pathlib
import re
import shutil
import sys
import tempfile

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
HEADER_PREFIX = "rm_fftlog_"
LANGUAGES = [
    "go",
    "python",
    "wasm",
    "r",
    "perl",
    "java",
    "csharp",
    "ada",
    "fortran",
    "matlab",
    "excel",
    "excel-xll",
    "cobol",
]
# Endings that do not change the function: the f32 form is the same function in another type.
ENDINGS = ("_f32", "_propagate", "_with", "_batch", "_detail")
# The form with an uncertainty ("_u") is compared as its own function.
# Functions that a user does not call (status text, error kind, work length, struct size).
NOT_CALLED = {
    "fht_scratch_len",
    "fht_u_scratch_len",
    "mellin_scratch_len",
    "status_text",
    "error_kind",
    "work_len",
    "struct_size",
    "detail_size",
}
# One table of rules: other names of a function in a language, after normalisation
# (lower case, no "_"). Key: base name of the header; value: other accepted names.
ALIASES = {
    "new": ["complex", "newcomplex", "cnew", "fftlogcomplex"],
    "from_f64": ["fromf64", "fromfloat64"],
    "to_f64": ["tof64", "tofloat64"],
    "ln": [],
    "is_finite": ["finite"],
    "log_grid": ["grid"],
    "coefficients": ["coefficient", "coefficients"],
}
SOURCE_EXT = {
    ".go",
    ".py",
    ".rs",
    ".js",
    ".mjs",
    ".ts",
    ".d.ts",
    ".r",
    ".R",
    ".c",
    ".h",
    ".pm",
    ".pl",
    ".t",
    ".java",
    ".cs",
    ".ads",
    ".adb",
    ".f90",
    ".m",
    ".cob",
    ".cpy",
    ".json",
    ".html",
    ".Rd",
    ".sh",
    ".toml",
    ".xml",
}
SKIP_DIRS = {
    "node_modules",
    "target",
    ".git",
    "tests",
    "test",
    "example",
    "examples",
    "tools",
    "man",
}


def norm(name):
    out = re.sub(r"[_\W]", "", name).lower()
    return (
        out[len("rmfftlog") :] if out.startswith("rmfftlog") and len(out) > 8 else out
    )


def header_functions(root):
    inc = os.path.join(root, "capi", "include")
    names = []
    for f in sorted(os.listdir(inc)):
        if f.endswith(".h"):
            text = pathlib.Path(os.path.join(inc, f)).read_text(encoding="utf-8")
            names += re.findall(r"\b" + HEADER_PREFIX + r"([a-z0-9_]+)\s*\(", text)
    if not names:
        raise SystemExit("ERROR: no function name found in capi/include/")
    return names


def base_names(names):
    out = []
    for n in names:
        base = n
        changed = True
        while changed:
            changed = False
            for e in ENDINGS:
                if base.endswith(e) and base != e:
                    base = base[: -len(e)]
                    changed = True
        if base not in out:
            out.append(base)
    return out


def source_idents(root, lang):
    top = os.path.join(root, lang)
    found = set()
    for d, dirs, files in os.walk(top):
        dirs[:] = [
            x
            for x in dirs
            if x not in SKIP_DIRS or lang == "cobol" and x in ("test", "example")
        ]
        for f in files:
            if f.lower().startswith("readme") and lang != "cobol":
                continue
            if not (
                os.path.splitext(f)[1] in SOURCE_EXT
                or f in ("NAMESPACE",)
                or lang == "cobol"
                and f.endswith(".md")
            ):
                continue
            try:
                text = pathlib.Path(os.path.join(d, f)).read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError):
                continue
            if lang == "cobol":
                # A program calls the C function by its literal; the page documents the call in a table row.
                for m in re.findall(r'CALL\s+"rm_fftlog_([a-z0-9_]+)"', text):
                    found.add(norm(m))
                for m in re.findall(r"^\|\s*`([a-z0-9_]+)\(", text, re.MULTILINE):
                    found.add(norm(m))
                continue
            # Split camelCase / PascalCase words into one normalised identifier each.
            for ident in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", text):
                found.add(norm(ident))
            # Matlab file names and R names: the file name is an identifier too.
            found.add(norm(os.path.splitext(f)[0]))
    return found


def parse_exceptions(root):
    path = os.path.join(root, "docs", "language-coverage.md")
    rows = []
    errors = []
    if not os.path.exists(path):
        return rows, ["docs/language-coverage.md is missing"]
    for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip("|").split("|")]
        if (
            len(cells) < 3
            or cells[0].lower() == "language"
            or set(cells[0]) <= set("-: ")
        ):
            continue
        rows.append((cells[0], cells[1], cells[2]))
    return rows, errors


def check(root):
    """Return (errors, report lines)."""
    errors = []
    report = []
    bases = base_names(header_functions(root))
    rows, perr = parse_exceptions(root)
    errors += perr
    excepted = {}
    for lang, fn, reason in rows:
        if lang not in LANGUAGES:
            errors.append(f"language-coverage.md: unknown language {lang!r}")
        if fn not in bases:
            errors.append(f"language-coverage.md: unknown function {fn!r}")
        if re.search(r"not\s+written\s+yet", reason, re.IGNORECASE) or len(reason) < 8:
            errors.append(f"{lang}: exception for {fn} has no real reason ({reason!r})")
        excepted[(lang, fn)] = reason
    used = set()
    page = os.path.join(root, "docs", "pages", "functions.md")
    page_text = (
        pathlib.Path(page).read_text(encoding="utf-8") if os.path.exists(page) else ""
    )
    for (lang, fn), reason in excepted.items():
        if f"| {lang} | `{fn}` | {reason} |" not in page_text and lang in LANGUAGES:
            errors.append(
                f"docs/pages/functions.md does not say the same as the table for {lang} {fn}"
            )
    for lang in LANGUAGES:
        if not os.path.isdir(os.path.join(root, lang)):
            errors.append(f"{lang}: language folder is missing")
            continue
        idents = source_idents(root, lang)
        have = 0
        for b in bases:
            if b in NOT_CALLED:
                continue
            accepted = {norm(b)} | {norm(a) for a in ALIASES.get(b, [])}
            present = bool(accepted & idents)
            if present:
                have += 1
                if (lang, b) in excepted:
                    errors.append(
                        f"{lang}: exception for {b} is not necessary (the function is there)"
                    )
                    used.add((lang, b))
            elif (lang, b) in excepted:
                used.add((lang, b))
            else:
                errors.append(f"{lang}: function {b} is absent")
        total = len([b for b in bases if b not in NOT_CALLED])
        report.append(f"{lang}: {have} functions of {total}")
    for key in excepted:
        if key not in used and key[0] in LANGUAGES:
            errors.append("{}: exception for {} is not necessary".format(*key))
    return errors, report


def self_test():
    """Copy one folder, remove one function, and expect the check to name it."""
    root = ROOT
    bases = [b for b in base_names(header_functions(root)) if b not in NOT_CALLED]
    fn = "hankel_ogata_nodes" if "hankel_ogata_nodes" in bases else bases[-1]
    lang = "python"
    with tempfile.TemporaryDirectory() as tmp:
        for part in ("capi", "docs"):  # docs holds the table and the page
            shutil.copytree(
                os.path.join(root, part),
                os.path.join(tmp, part),
                ignore=shutil.ignore_patterns("target", "node_modules"),
            )
        shutil.copytree(
            os.path.join(root, lang),
            os.path.join(tmp, lang),
            ignore=shutil.ignore_patterns("target", "node_modules"),
        )
        # remove the function: delete each identifier that matches it, in all source files
        accepted = {norm(fn)} | {norm(a) for a in ALIASES.get(fn, [])}
        for d, _dirs, files in os.walk(os.path.join(tmp, lang)):
            for f in files:
                p = os.path.join(d, f)
                try:
                    text = pathlib.Path(p).read_text(encoding="utf-8")
                except (UnicodeDecodeError, OSError):
                    continue
                new = re.sub(
                    r"[A-Za-z_][A-Za-z0-9_]*",
                    lambda m: "removed" if norm(m.group(0)) in accepted else m.group(0),
                    text,
                )
                if new != text:
                    pathlib.Path(p).write_text(new, encoding="utf-8")
        # other languages are not in the copy: only the copied language is judged
        errs, _ = check_one(tmp, lang)
        want = f"{lang}: function {fn} is absent"
        if want not in errs:
            print(f"SELF-TEST FAIL: the check did not name {fn} in {lang}")
            return 1
        # a bad reason and an unnecessary exception must fail too
        table = os.path.join(tmp, "docs", "language-coverage.md")
        with open(table, "a", encoding="utf-8") as fh:
            fh.write(
                "| python | `ln` | Not written yet |\n| python | `fht` | A reason that is long enough |\n"
            )
        errs, _ = check_one(tmp, lang)
        if not any("no real reason" in e for e in errs) or not any(
            "not necessary" in e and "fht" in e for e in errs
        ):
            print("SELF-TEST FAIL: a bad exception was not refused")
            return 1
    print(f"SELF-TEST OK: the check names {fn} in {lang} and refuses bad exceptions")
    return 0


def check_one(root, lang):
    global LANGUAGES
    saved = LANGUAGES
    LANGUAGES = [lang]
    try:
        return check(root)
    finally:
        LANGUAGES = saved


def main(argv):
    if "--self-test" in argv:
        return self_test()
    errors, report = check(ROOT)
    for line in report:
        print(line)
    for e in errors:
        print("ERROR: " + e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
