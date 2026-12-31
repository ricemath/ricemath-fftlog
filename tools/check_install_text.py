#!/usr/bin/env python3
"""Check that the pages for users do not say that a package is absent from a registry.

A page for users must never say "not on NuGet yet" or a similar sentence: the text
would be untrue after a release, and a registry keeps a page for ever.
Usage: check_install_text.py [--self-test] [ROOT]
"""
import os
import re
import sys
import tempfile

REGISTRIES = r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
# "not on", "not yet on" or "not in" before a registry name.
ABSENT = re.compile(r"\bnot\s+(?:yet\s+)?(?:on|in)\s+" + REGISTRIES, re.IGNORECASE)
# Words that a page can say to show a registry is absent.
ABSENT_WORDS = re.compile(r"\bnothing is published yet\b", re.IGNORECASE)

PAGE_DIRS = ["docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel", "go", "r", "php", "swift", "ada", "capi", "cobol", "fortran", "matlab", "excel-xll"]
SKIP_DIRS = {"worker-notes", "sverif", "target", "node_modules", ".git"}


def pages(root):
    """Yield the Markdown pages for users: README.md and the .md files of the language folders and docs/."""
    for name in ["README.md"]:
        path = os.path.join(root, name)
        if os.path.isfile(path):
            yield path
    for folder in PAGE_DIRS:
        top = os.path.join(root, folder)
        for dirpath, dirnames, filenames in os.walk(top):
            dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
            for filename in filenames:
                if filename.endswith(".md") and not filename.startswith("CHANGELOG"):
                    yield os.path.join(dirpath, filename)


def check_text(text):
    """Return the (line number, line) pairs that say a package is absent."""
    hits = []
    for number, line in enumerate(text.splitlines(), 1):
        if ABSENT.search(line) or ABSENT_WORDS.search(line):
            hits.append((number, line.strip()))
    return hits


def check_root(root):
    """Return the list of problem strings, one per bad line, naming the page."""
    problems = []
    for path in sorted(pages(root)):
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        for number, line in check_text(text):
            rel = os.path.relpath(path, root)
            problems.append("%s:%d: says a package is absent: %s" % (rel, number, line))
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
        os.makedirs(os.path.join(tmp, "docs"))
        with open(os.path.join(tmp, "docs", "bad.md"), "w", encoding="utf-8") as handle:
            handle.write("The package is not on NuGet yet\n")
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
