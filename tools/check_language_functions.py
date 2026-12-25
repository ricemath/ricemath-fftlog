"""Check that each language folder has each function of the C header.

Standard library only. Run: python3 -I tools/check_language_functions.py [--self-test]
The names come from capi/include/*.h (never a fixed count). Each language folder is read as
source (not README files; the cobol folder is the only one where a README counts).
The exceptions are in docs/language-coverage.md (one table); docs/pages/functions.md says the same.
"""

import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER_PREFIX = "rm_fftlog_"
LANGUAGES = (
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
)
# Endings that do not change the function: the f32 form is the same function in another type.
# The form with an uncertainty ("_u") is compared as its own function.
ENDINGS = ("_f32", "_propagate", "_with", "_batch", "_detail")
# Functions that a user does not call (status text, error kind, work length, struct size).
NOT_CALLED = frozenset(
    {
        "fht_scratch_len",
        "fht_u_scratch_len",
        "mellin_scratch_len",
        "status_text",
        "error_kind",
        "work_len",
        "struct_size",
        "detail_size",
    },
)
# Name rules, one table. Names are compared in lower case, without "_" and without the header
# prefix. Key: base name of the header. Value: other accepted names.
ALIASES = {
    "new": ["complex", "newcomplex", "cnew", "fftlogcomplex"],
    "from_f64": ["fromf64", "fromfloat64"],
    "to_f64": ["tof64", "tofloat64"],
    "is_finite": ["finite"],
    "log_grid": ["grid"],
    "coefficients": ["coefficient"],
}
SOURCE_EXT = frozenset(
    {
        ".go",
        ".py",
        ".rs",
        ".js",
        ".mjs",
        ".ts",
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
    },
)
SKIP_DIRS = frozenset(
    {"node_modules", "target", ".git", "tests", "test", "example", "examples", "tools", "man"},
)
PREFIX_LEN = len("rmfftlog")
MIN_REASON = 8
MIN_CELLS = 3


def norm(name: str) -> str:
    """Normalise a name: lower case, no `_`, no header prefix."""
    out = re.sub(r"[_\W]", "", name).lower()
    return out[PREFIX_LEN:] if out.startswith("rmfftlog") and len(out) > PREFIX_LEN else out


def header_functions(root: Path) -> list[str]:
    """Return the function names of the headers in capi/include/."""
    names: list[str] = []
    for header in sorted((root / "capi" / "include").glob("*.h")):
        text = header.read_text(encoding="utf-8")
        names += re.findall(r"\b" + HEADER_PREFIX + r"([a-z0-9_]+)\s*\(", text)
    if not names:
        print("ERROR: no function name found in capi/include/")
        sys.exit(1)
    return names


def base_names(names: list[str]) -> list[str]:
    """Remove the endings that do not change the function; keep the order, drop duplicates."""
    out: list[str] = []
    for name in names:
        base = name
        changed = True
        while changed:
            changed = False
            for ending in ENDINGS:
                if base.endswith(ending) and base != ending:
                    base = base[: -len(ending)]
                    changed = True
        if base not in out:
            out.append(base)
    return out


def is_source(lang: str, path: Path) -> bool:
    """Tell whether a file counts as source for a language."""
    if lang == "cobol" and path.suffix == ".md":
        return True
    return path.suffix in SOURCE_EXT or path.name == "NAMESPACE"


def cobol_names(text: str) -> set[str]:
    """Names that a COBOL program calls, and names in the table rows of the page."""
    found = {norm(m) for m in re.findall(r'CALL\s+"rm_fftlog_([a-z0-9_]+)"', text)}
    found |= {norm(m) for m in re.findall(r"^\|\s*`([a-z0-9_]+)\(", text, re.MULTILINE)}
    return found


def source_idents(root: Path, lang: str) -> set[str]:
    """Return the normalised identifiers of the source files of a language folder."""
    found: set[str] = set()
    cobol = lang == "cobol"
    skip = SKIP_DIRS - {"test", "example"} if cobol else SKIP_DIRS
    for path in sorted((root / lang).rglob("*")):
        rel = path.relative_to(root / lang)
        if not path.is_file() or any(part in skip for part in rel.parts[:-1]):
            continue
        if path.name.lower().startswith("readme") and not cobol:
            continue
        if not is_source(lang, path):
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        if cobol:
            found |= cobol_names(text)
            continue
        found |= {norm(i) for i in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", text)}
        found.add(norm(path.stem))
    return found


def parse_exceptions(root: Path) -> tuple[list[tuple[str, str, str]], list[str]]:
    """Read the table of docs/language-coverage.md: language, function, reason."""
    path = root / "docs" / "language-coverage.md"
    if not path.exists():
        return [], ["docs/language-coverage.md is missing"]
    rows = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        stripped = raw.strip()
        if not stripped.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in stripped.strip("|").split("|")]
        if len(cells) < MIN_CELLS or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        rows.append((cells[0], cells[1], cells[2]))
    return rows, []


def check_exceptions(
    root: Path,
    bases: list[str],
    languages: tuple[str, ...],
) -> tuple[dict[tuple[str, str], str], list[str]]:
    """Check each row of the table; return the rows by key and the errors."""
    rows, errors = parse_exceptions(root)
    page = root / "docs" / "pages" / "functions.md"
    page_text = page.read_text(encoding="utf-8") if page.exists() else ""
    excepted: dict[tuple[str, str], str] = {}
    for lang, fn, reason in rows:
        if lang not in LANGUAGES:
            errors.append(f"language-coverage.md: unknown language {lang!r}")
        if fn not in bases:
            errors.append(f"language-coverage.md: unknown function {fn!r}")
        if re.search(r"not\s+written\s+yet", reason, re.IGNORECASE) or len(reason) < MIN_REASON:
            errors.append(f"{lang}: exception for {fn} has no real reason ({reason!r})")
        if lang in languages and f"| {lang} | `{fn}` | {reason} |" not in page_text:
            errors.append(
                f"docs/pages/functions.md does not say the same as the table for {lang} {fn}",
            )
        excepted[(lang, fn)] = reason
    return excepted, errors


def accepted_names(base: str) -> set[str]:
    """Return the normalised names that count as the function `base`."""
    return {norm(base)} | {norm(a) for a in ALIASES.get(base, [])}


def check(
    root: Path,
    languages: tuple[str, ...] = LANGUAGES,
) -> tuple[list[str], list[str]]:
    """Return (errors, report lines)."""
    report: list[str] = []
    bases = base_names(header_functions(root))
    called = [b for b in bases if b not in NOT_CALLED]
    excepted, errors = check_exceptions(root, bases, languages)
    used: set[tuple[str, str]] = set()
    for lang in languages:
        if not (root / lang).is_dir():
            errors.append(f"{lang}: language folder is missing")
            continue
        idents = source_idents(root, lang)
        have = 0
        for base in called:
            present = bool(accepted_names(base) & idents)
            key = (lang, base)
            if present:
                have += 1
                if key in excepted:
                    errors.append(f"{lang}: exception for {base} is not necessary (it is there)")
            elif key not in excepted:
                errors.append(f"{lang}: function {base} is absent")
            used.add(key)
        report.append(f"{lang}: {have} functions of {len(called)}")
    errors += [
        f"{lang}: exception for {fn} is not necessary"
        for (lang, fn) in excepted
        if lang in languages and (lang, fn) not in used
    ]
    return errors, report


def remove_function(folder: Path, base: str) -> None:
    """Replace each identifier of a function in the source of a folder."""
    accepted = accepted_names(base)
    for path in folder.rglob("*"):
        if not path.is_file():
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        new = re.sub(
            r"[A-Za-z_][A-Za-z0-9_]*",
            lambda m: "removed" if norm(m.group(0)) in accepted else m.group(0),
            text,
        )
        if new != text:
            path.write_text(new, encoding="utf-8")


def self_test() -> int:
    """Copy one folder, remove one function, and expect the check to name it."""
    called = [b for b in base_names(header_functions(ROOT)) if b not in NOT_CALLED]
    fn = "hankel_ogata_nodes" if "hankel_ogata_nodes" in called else called[-1]
    lang = "python"
    ignore = shutil.ignore_patterns("target", "node_modules", "__pycache__")
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        for part in ("capi", "docs", lang):
            shutil.copytree(ROOT / part, tmp_root / part, ignore=ignore)
        remove_function(tmp_root / lang, fn)
        errs, _ = check(tmp_root, (lang,))
        if f"{lang}: function {fn} is absent" not in errs:
            print(f"SELF-TEST FAIL: the check did not name {fn} in {lang}")
            return 1
        # A bad reason and an unnecessary exception must fail too.
        table = tmp_root / "docs" / "language-coverage.md"
        with table.open("a", encoding="utf-8") as handle:
            handle.write("| python | `ln` | Not written yet |\n")
            handle.write("| python | `fht` | A reason that is long enough |\n")
        errs, _ = check(tmp_root, (lang,))
        bad_reason = any("no real reason" in e for e in errs)
        unnecessary = any("not necessary" in e and "fht" in e for e in errs)
        if not (bad_reason and unnecessary):
            print("SELF-TEST FAIL: a bad exception was not refused")
            return 1
    print(f"SELF-TEST OK: the check names {fn} in {lang} and refuses bad exceptions")
    return 0


def main(argv: list[str]) -> int:
    """Run the check, or the self-test with `--self-test`."""
    if "--self-test" in argv:
        return self_test()
    errors, report = check(ROOT)
    for line in report:
        print(line)
    for error in errors:
        print("ERROR: " + error)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
