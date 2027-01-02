"""Checks of the Blood step: no foreign code, the names of src/ and the page example.

Usage: check_blood.py names | foreign | page OUTDIR
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "blood/README.md"
# A number form with one of these endings needs the shared number types as a Blood package.
FORM_ENDINGS = ("_ratio", "_i64", "_propagate")


def rust_names() -> set[str]:
    """Return the public function names of src/, with the forms of the macros."""
    names: set[str] = set()
    for path in (ROOT / "src").rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        names.update(re.findall(r"^\s*pub fn (\w+)", text, re.MULTILINE))
    return {name.removesuffix("_f32") for name in names}


def blood_names() -> set[str]:
    """Return the public function names of blood/fftlog/, without the f32 ending."""
    names: set[str] = set()
    for path in (ROOT / "blood/fftlog").glob("*.blood"):
        text = path.read_text(encoding="utf-8")
        found = re.findall(r"^pub fn (?:\w+\.)?(\w+)", text, re.MULTILINE)
        names.update(name.removesuffix("_f32") for name in found)
    return names


def named_on_page() -> set[str]:
    """Return the names on the line that starts with Not in this language:."""
    text = PAGE.read_text(encoding="utf-8")
    match = re.search(r"^Not in this language: (.+)$", text, re.MULTILINE)
    if not match:
        sys.exit("blood/README.md: no line that starts with Not in this language:")
    return {word.removesuffix("_f32") for word in re.findall(r"\w+", match.group(1))}


def names() -> None:
    """Fail for a public name of src/ that is in neither the package nor the page line."""
    page = named_on_page()
    have = blood_names()
    missing = sorted(
        name for name in rust_names()
        if name not in have and name not in page and not name.endswith(FORM_ENDINGS)
    )
    if missing:
        sys.exit(
            "public names of src/ in neither blood/fftlog/ nor the line "
            "Not in this language: " + ", ".join(missing)
        )
    print(f"blood names: ok, {len(rust_names())} names of src/")


def foreign() -> None:
    """Fail when Blood code or a package links foreign code."""
    bad = []
    for path in (ROOT / "blood").rglob("*.blood"):
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))
        if re.search(r"\bextern\b", code):
            bad.append(f"{path.relative_to(ROOT)}: extern")
        if path.name == "package.blood" and re.search(r"\b(ffi|allow_ffi|allow_callbacks)\b", code):
            bad.append(f"{path.relative_to(ROOT)}: ffi")
    library = re.compile(r"\bcc\b|\bgcc\b|\bclang\b|LD_LIBRARY_PATH|cargo build|capi")
    bad.extend(
        f"{path.relative_to(ROOT)}: builds or links a library"
        for path in (ROOT / "blood").rglob("*.sh")
        if library.search(path.read_text(encoding="utf-8"))
    )
    if bad:
        sys.exit("\n".join(bad))
    print("blood foreign code: none")


def page(out: pathlib.Path) -> None:
    """Write the code and the output of the example of the page; fail when the code differs."""
    text = PAGE.read_text(encoding="utf-8")
    pattern = r"\n## Example\n.*?```blood\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)\n```"
    match = re.search(pattern, text, re.DOTALL)
    if not match:
        sys.exit("blood/README.md: no example with its output")
    code, want = match.groups()
    if (ROOT / "blood/example/main.blood").read_text(encoding="utf-8").rstrip("\n") != code:
        sys.exit("the example of blood/README.md differs from blood/example/main.blood")
    (out / "page-expected.txt").write_text(want + "\n", encoding="utf-8")
    print("blood page example: code ok")


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    if command == "names":
        names()
    elif command == "foreign":
        foreign()
    elif command == "page" and len(sys.argv) > 2:
        page(pathlib.Path(sys.argv[2]))
    else:
        sys.exit(__doc__)
