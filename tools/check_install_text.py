"""Check that the pages for users do not say that a package is absent from a registry.

A page for users must never say "not on NuGet yet" or a similar sentence: the text
would be untrue after a release, and a registry keeps a page for ever.
Usage: check_install_text.py [--self-test] [ROOT]
"""

import re
import sys
import tempfile
from pathlib import Path

REGISTRIES = r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
# "not on", "not yet on" or "not in" before a registry name.
ABSENT = re.compile(r"\bnot\s+(?:yet\s+)?(?:on|in)\s+" + REGISTRIES, re.IGNORECASE)
# Words that a page can say to show a registry is absent.
ABSENT_WORDS = re.compile(r"\bnothing is published yet\b", re.IGNORECASE)

PAGE_DIRS = (
    "docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel",
    "go", "r", "php", "swift", "ada", "capi", "cobol", "fortran", "matlab", "excel-xll",
)
SKIP_DIRS = {"worker-notes", "sverif", "target", "node_modules", ".git"}


def pages(root: Path) -> list[Path]:
    """Return the Markdown pages for users: README.md and the .md files of the folders."""
    found = []
    readme = root / "README.md"
    if readme.is_file():
        found.append(readme)
    for folder in PAGE_DIRS:
        base = root / folder
        if not base.is_dir():
            continue
        for path in base.rglob("*.md"):
            if any(part in SKIP_DIRS for part in path.relative_to(root).parts):
                continue
            if not path.name.startswith("CHANGELOG"):
                found.append(path)
    return found


def check_text(text: str) -> list[tuple[int, str]]:
    """Return the (line number, line) pairs that say a package is absent."""
    return [
        (number, line.strip())
        for number, line in enumerate(text.splitlines(), 1)
        if ABSENT.search(line) or ABSENT_WORDS.search(line)
    ]


def check_root(root: Path) -> list[str]:
    """Return the list of problem strings, one per bad line, naming the page."""
    problems = []
    for path in sorted(pages(root)):
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(root).as_posix()
        for number, line in check_text(text):
            problems.append(f"{rel}:{number}: says a package is absent: {line}")
    return problems


def self_test() -> None:
    """Check that the rule fails a bad sentence and passes the install form."""
    assert check_text("The package is not on NuGet yet")
    assert check_text("It is not yet on PyPI.")
    assert check_text("It is not in Maven Central.")
    assert check_text("Nothing is published yet.")
    assert not check_text("Install it with `dotnet add package RiceMath.Fftlog`.")
    assert not check_text("If the registry does not have this version, build it from the source:")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        docs = root / "docs"
        docs.mkdir(parents=True)
        (docs / "bad.md").write_text("The package is not on NuGet yet\n", encoding="utf-8")
        problems = check_root(root)
        assert len(problems) == 1, problems
        assert "docs/bad.md:1" in problems[0], problems
    print("check_install_text self-test: OK")


def main(argv: list[str]) -> int:
    """Run the check on the repository (or on ROOT) and report the bad lines."""
    if "--self-test" in argv:
        self_test()
        return 0
    args = [a for a in argv if not a.startswith("--")]
    root = Path(args[0]) if args else Path(__file__).resolve().parent.parent
    problems = check_root(root)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("check_install_text: no page says that a package is absent")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
