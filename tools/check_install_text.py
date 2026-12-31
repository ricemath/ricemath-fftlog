"""Check that the pages for users do not say that a package is absent from a registry.

A page for users must never say "not on NuGet yet" or a similar sentence: the text
would be untrue after a release, and a registry keeps a page for ever.
Usage: check_install_text.py [--self-test] [ROOT]
"""
import os
import re
import sys
import tempfile
from pathlib import Path

REGISTRIES = r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
# "not on", "not yet on" or "not in" before a registry name.
ABSENT = re.compile(r"\bnot\s+(?:yet\s+)?(?:on|in)\s+" + REGISTRIES, re.IGNORECASE)
# Words that a page can say to show a registry is absent.
ABSENT_WORDS = re.compile(r"\bnothing is published yet\b", re.IGNORECASE)

PAGE_DIRS = ("docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel", "go", "r", "php", "swift", "ada", "capi", "cobol", "fortran", "matlab", "excel-xll")
SKIP_DIRS = {"worker-notes", "sverif", "target", "node_modules", ".git"}


def pages(root):
    """Yield the Markdown pages for users: README.md and the .md files of the language folders and docs/."""
    readme = os.path.join(root, "README.md")
    if os.path.isfile(readme):
        yield readme
    for folder in PAGE_DIRS:
        for dirpath, dirnames, filenames in os.walk(os.path.join(root, folder)):
            dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
            for filename in filenames:
                if filename.endswith(".md") and not filename.startswith("CHANGELOG"):
                    yield os.path.join(dirpath, filename)


def check_text(text):
    """Return the (line number, line) pairs that say a package is absent."""
    return [
        (number, line.strip())
        for number, line in enumerate(text.splitlines(), 1)
        if ABSENT.search(line) or ABSENT_WORDS.search(line)
    ]


def check_root(root):
    """Return the list of problem strings, one per bad line, naming the page."""
    problems = []
    for path in sorted(pages(root)):
        text = Path(path).read_text(encoding="utf-8")
        rel = os.path.relpath(path, root)
        problems.extend(f"{rel}:{number}: says a package is absent: {line}" for number, line in check_text(text))
    return problems


def self_test():
    """Check that the rule fails a bad sentence and passes the install form."""
    assert check_text("The package is not on NuGet yet")
    assert check_text("It is not yet on PyPI.")
    assert check_text("It is not in Maven Central.")
    assert check_text("Nothing is published yet.")
    assert not check_text("Install it with `dotnet add package RiceMath.Fftlog`.")
    assert not check_text("If the registry does not have this version, build it from the source:")
    with tempfile.TemporaryDirectory() as tmp:
        docs = Path(tmp, "docs")
        docs.mkdir(parents=True)
        (docs / "bad.md").write_text("The package is not on NuGet yet\n", encoding="utf-8")
        problems = check_root(tmp)
        assert len(problems) == 1 and "docs/bad.md:1" in problems[0], problems
    print("check_install_text self-test: OK")


def main(argv):
    if "--self-test" in argv:
        self_test()
        return 0
    args = [a for a in argv if not a.startswith("--")]
    root = args[0] if args else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    problems = check_root(root)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("check_install_text: no page says that a package is absent")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
