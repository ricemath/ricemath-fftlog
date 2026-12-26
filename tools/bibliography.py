"""Register of sources and methods for the public functions (Python standard library only).

Run: python3 -I tools/bibliography.py --check   (the gate runs this)
     python3 -I tools/bibliography.py --write   (makes the generated files)
Add --root DIR to work on another tree (the tests use small samples).
The form is explained in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
BIB = {"paper": "article", "book": "book", "report": "techreport"}
PHRASE = {
    "formula": "the formula is published in",
    "algorithm": "the algorithm is described in",
    "constants": "the constants are published in",
    "range": "the valid range is described in",
}
STATE = {"direct": "read directly", "via": "read through {via}", "none": "not read"}


def load_toml(path: Path) -> dict:
    """Return a TOML file as a dict, or an empty dict when it is missing."""
    if not path.exists():
        return {}
    with path.open("rb") as handle:
        return tomllib.load(handle)


def read_lines(path: Path) -> list[str]:
    """Return the non-empty lines of a list file, or an empty list."""
    if not path.exists():
        return []
    return [x for x in path.read_text(encoding="utf-8").splitlines() if x.strip()]


def discover(root: Path) -> tuple[dict[str, tuple[Path, int]], set[str]]:
    """Return the public functions of src/ with their place, and the public type names."""
    found: dict[str, tuple[Path, int]] = {}
    types: set[str] = set()
    for path in sorted((root / "src").glob("*.rs")):
        context = None
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("impl"):
                match = re.match(r"impl(?:<.*?>)?\s+(\w+)", line)
                context = None if " for " in line or not match else match.group(1)
            elif line.startswith("}"):
                context = None
            kind = re.match(r"pub (?:struct|enum|trait) (\w+)", line)
            if kind:
                types.add(kind.group(1))
            fn = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
            if fn:
                if not fn.group(1):
                    found[fn.group(2)] = (path, number)
                elif context:
                    found[f"{context}::{fn.group(2)}"] = (path, number)
    return found, types


def capital(text: str) -> str:
    """Return the text with its first letter in capitals."""
    return text[:1].upper() + text[1:]


def slug(heading: str) -> str:
    """Return the anchor of a heading as the repository host makes it."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def headings(path: Path) -> set[str]:
    """Return the anchors of the headings of a Markdown file."""
    if not path.exists():
        return set()
    return {
        slug(m.group(1))
        for m in re.finditer(r"^#+\s+(.*)$", path.read_text(encoding="utf-8"), re.MULTILINE)
    }


class Register:
    """The works, the function entries and the gap list of one tree."""

    def __init__(self, root: Path) -> None:
        """Read the register files and the public functions of the tree under `root`."""
        self.root = root
        self.works = load_toml(root / "docs/bibliography/works.toml")
        self.funcs = load_toml(root / "docs/bibliography/functions.toml")
        self.gaps: dict[str, str] = {}
        for line in read_lines(root / "docs/missing-citations.txt"):
            name, _, reason = line.partition("\t")
            self.gaps[name] = reason
        self.first = {x.strip() for x in read_lines(root / "docs/bibliography/first-gaps.txt")}
        self.public, self.types = discover(root)

    def entry(self, name: str) -> dict | None:
        """Return the entry of a name, the plain accessor entry of its type, or None."""
        if name in self.funcs:
            return self.funcs[name]
        return self.funcs.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None

    def complete(self, name: str, seen: frozenset = frozenset()) -> bool:
        """Say whether the entry is complete by the rule of the README."""
        entry = self.funcs.get(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind in ("definition", "derived"):
            return bool(entry.get("method"))
        if kind == "same-as":
            return self.complete(entry.get("of", ""), seen | {name})
        for ref in entry.get("refs", []):
            real = ref.get("locator", "") not in ("", "missing")
            if real and ref.get("read") in ("direct", "via"):
                return True
        return False

    def check(self) -> list[str]:
        """Return the faults, each with the name and what to write."""
        faults = [
            f'{name}: no entry; add ["{name}"] to docs/bibliography/functions.toml '
            "with its method section"
            for name in self.public
            if self.entry(name) is None and name not in self.gaps
        ]
        for name, entry in self.funcs.items():
            faults += self.check_entry(name, entry)
        for name in self.gaps:
            faults += self.check_gap(name)
        faults += [
            f"{name}: incomplete; add a line 'name<TAB>reason' to docs/missing-citations.txt"
            for name in self.funcs
            if self.exists(name) and not self.complete(name) and name not in self.gaps
        ]
        return faults + self.check_specs()

    def check_gap(self, name: str) -> list[str]:
        """Return the faults of one line of the gap list."""
        out = []
        if name not in self.first:
            out.append(
                f"{name}: not in docs/bibliography/first-gaps.txt; "
                "the gap list may only get shorter, so close the gap"
            )
        if not self.exists(name):
            out.append(f"{name}: in docs/missing-citations.txt but not in src/")
        elif name in self.funcs and self.complete(name):
            out.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        return out

    def exists(self, name: str) -> bool:
        """Say whether a name is a public function or the accessor entry of a public type."""
        return name in self.public or (name.endswith("::*") and name[:-3] in self.types)

    def check_entry(self, name: str, entry: dict) -> list[str]:
        """Return the faults of one function entry."""
        out = []
        if not self.exists(name):
            out.append(f"{name}: does not exist in src/; remove the entry or fix the name")
        kind = entry.get("kind")
        if kind not in KINDS:
            out.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if entry.get("of") not in self.funcs:
                out.append(f"{name}: same-as needs `of` = the key of the plain function")
            if entry.get("refs"):
                out.append(f"{name}: a same-as entry has no refs")
        else:
            method = entry.get("method", "")
            path, _, heading = method.partition("#")
            if (
                not method
                or not path.startswith("docs/methods/")
                or heading not in headings(self.root / path)
            ):
                out.append(
                    f"{name}: write a section in docs/methods/<module>.md and set "
                    'method = "docs/methods/<module>.md#<heading>"'
                )
        for ref in entry.get("refs", []):
            out += self.check_ref(name, ref)
        return out

    def check_ref(self, name: str, ref: dict) -> list[str]:
        """Return the faults of one ref."""
        out = []
        work = ref.get("work")
        if work not in self.works:
            out.append(
                f"{name}: ref names no work ({work!r}); add it to docs/bibliography/works.toml"
            )
        if ref.get("role") not in ROLES:
            out.append(f"{name}: ref role must be one of {sorted(ROLES)}")
        read = ref.get("read")
        if read not in READS:
            out.append(f"{name}: ref read must be direct, via or none")
        if read == "via" and ref.get("via") not in self.works:
            out.append(f"{name}: read = via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and ref.get("locator", "") in ("", "missing"):
            out.append(
                f"{name}: a {read} ref to {work} needs a locator (page, section or equation)"
            )
        return out

    def register_read(self, work: str) -> int:
        """Return the highest read rank that the register gives to a work."""
        best = 0
        for entry in self.funcs.values():
            for ref in entry.get("refs", []):
                if ref.get("work") == work:
                    best = max(best, RANK.get(ref.get("read"), 0))
        return best

    def check_specs(self) -> list[str]:
        """Return the faults of `work:` keys in the spec files."""
        out = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            text = path.read_text(encoding="utf-8")
            blocks = re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]
            for block in blocks:
                work = re.search(r"^\s+work:\s*(.+)$", block, re.MULTILINE)
                read = re.search(r"^\s+read:\s*(\w+)", block, re.MULTILINE)
                if not work:
                    continue
                for key in [k.strip() for k in work.group(1).split(",")]:
                    if key not in self.works:
                        out.append(
                            f"{path.name}: work {key!r} is not in docs/bibliography/works.toml"
                        )
                    elif read and RANK.get(read.group(1), 0) > self.register_read(key):
                        out.append(
                            f"{path.name}: read {read.group(1)} for {key} says more "
                            "than the register; lower it"
                        )
        return out

    # ----- text of the generated files -----

    def cite(self, key: str) -> str:
        """Return a short author and year for a work."""
        work = self.works.get(key, {})
        first = (work.get("authors") or ["unknown"])[0].split(",")[0]
        return f"{first} {work.get('year', '')}".strip()

    def ref_text(self, ref: dict) -> str:
        """Return one ref in plain words."""
        state = STATE.get(ref.get("read") or "", "not read").format(via=ref.get("via", ""))
        loc = "" if ref.get("locator", "missing") == "missing" else f", at {ref['locator']}"
        phrase = PHRASE.get(ref.get("role") or "", "see also")
        return f"{phrase} `{ref.get('work')}` ({self.cite(ref.get('work') or '')}{loc}); {state}"

    def sources(self, name: str) -> list[str]:
        """Return the plain sentences about one function."""
        entry = self.funcs[name]
        kind = entry.get("kind")
        out = [self.ref_text(r) for r in entry.get("refs", [])]
        if kind == "derived":
            out.append("derived in the method page from stated starting equations")
        elif kind == "definition":
            out.append("a definition; see the method page")
        elif kind == "same-as":
            out.append(f"the same method as `{entry.get('of')}`")
        if name in self.gaps:
            out.append(f"incomplete: {self.gaps[name]}")
        return out

    def doc_block(self, name: str, indent: str) -> list[str]:
        """Return the generated `# References` lines for one function."""
        lines = ["", "# References", ""]
        lines += [f"- {capital(text)}." for text in self.sources(name)]
        if self.funcs[name].get("method"):
            lines.append(f"- Method: `{self.funcs[name]['method']}`.")
        return [(indent + "///" + (" " + x if x else "")).rstrip() for x in lines]

    def counts(self) -> tuple[int, int]:
        """Return the number of public functions and of the complete ones."""
        total = len(self.public)
        done = sum(
            1
            for n in self.public
            if self.entry(n) and n not in self.gaps and self.complete(self.key(n))
        )
        return total, done

    def key(self, name: str) -> str:
        """Return the key of the entry that covers a name."""
        return name if name in self.funcs else name.split("::", maxsplit=1)[0] + "::*"

    def expected(self) -> dict[Path, str]:
        """Return the text of every generated file."""
        files: dict[Path, str] = {}
        files[self.root / "docs/bibliography/works.bib"] = self.bib()
        files[self.root / "docs/pages/bibliography.md"] = self.page()
        for path in {p for p, _ in self.public.values()}:
            files[path] = self.with_docs(path)
        page = self.root / "docs/pages/functions.md"
        if page.exists():
            files[page] = self.with_sources(page)
        readme = self.root / "README.md"
        if readme.exists():
            files[readme] = self.with_readme(readme)
        return files

    def with_docs(self, path: Path) -> str:
        """Return a source file with the `# References` part of each function."""
        lines = path.read_text(encoding="utf-8").split("\n")
        places = sorted(
            ((n, name) for name, (p, n) in self.public.items() if p == path), reverse=True
        )
        for number, name in places:
            if name not in self.funcs:
                continue
            end = number - 1
            while end >= 0 and lines[end].strip().startswith("#["):
                end -= 1
            start = end
            while start >= 0 and lines[start].lstrip().startswith("///"):
                start -= 1
            indent = lines[number][: len(lines[number]) - len(lines[number].lstrip())]
            doc = lines[start + 1 : end + 1]
            marker = next(
                (i for i, x in enumerate(doc) if x.strip() == "/// # References"), len(doc)
            )
            keep = doc[:marker]
            while keep and keep[-1].strip() == "///":
                keep.pop()
            lines[start + 1 : end + 1] = keep + self.doc_block(name, indent)
        return "\n".join(lines)

    def with_sources(self, path: Path) -> str:
        """Return the functions page with a Sources line in each function section."""
        lines = path.read_text(encoding="utf-8").split("\n")
        out: list[str] = []
        i = 0
        while i < len(lines):
            out.append(lines[i])
            head = re.match(r"### (\w+)\s*$", lines[i])
            i += 1
            if not head or head.group(1) not in self.funcs:
                continue
            body = []
            while i < len(lines) and not lines[i].startswith("#"):
                if not lines[i].startswith("**Sources:**"):
                    body.append(lines[i])
                i += 1
            while body and not body[-1].strip():
                body.pop()
            name = head.group(1)
            method = self.funcs[name].get("method", "")
            link = f" Method: [{method}](../../{method})." if method else ""
            text = "; ".join(self.sources(name)) + "."
            out += [*body, "", f"**Sources:** {capital(text)}{link}", ""]
        return "\n".join(out)

    def with_readme(self, path: Path) -> str:
        """Return the README with one line of true counts and a link."""
        total, done = self.counts()
        line = (
            f"Sources and methods: {done} of {total} public functions have a complete "
            f"source entry; {total - done} are in the gap list. "
            "See [the bibliography](docs/pages/bibliography.md)."
        )
        lines = path.read_text(encoding="utf-8").split("\n")
        for i, x in enumerate(lines):
            if x.startswith("Sources and methods:"):
                del lines[i : i + 2]
                break
        at = next((i for i, x in enumerate(lines) if x.startswith("## Release notes")), len(lines))
        lines[at:at] = [line, ""]
        return "\n".join(lines)

    def bib(self) -> str:
        """Return the BibTeX file."""
        out = ["% Generated by tools/bibliography.py --write. Do not edit by hand.", ""]
        for key, w in sorted(self.works.items()):
            out.extend(
                (
                    f"@{BIB.get(w.get('kind') or '', 'misc')}{{{key},",
                    "  author = {" + " and ".join(w.get("authors", [])) + "},",
                    "  title = {" + w.get("title", "") + "},",
                )
            )
            for field in (
                "year",
                "container",
                "volume",
                "issue",
                "pages",
                "publisher",
                "edition",
                "doi",
                "url",
            ):
                if field in w:
                    name = {
                        "container": "journal" if w.get("kind") == "paper" else "howpublished",
                        "issue": "number",
                    }.get(field, field)
                    out.append(f"  {name} = {{{w[field]}}},")
            out += ["}", ""]
        return "\n".join(out)

    def page(self) -> str:
        """Return the bibliography page."""
        out = [
            "# Bibliography",
            "",
            "<!-- Generated by tools/bibliography.py --write. Do not edit by hand. -->",
            "",
            "Each work, the functions that use it, and whether its text was read.",
            "",
        ]
        for key, w in sorted(self.works.items()):
            out += [
                f"## {key}",
                "",
                f"{'; '.join(w.get('authors', []))} ({w.get('year', '')}). {w.get('title', '')}.",
            ]
            if "container" in w:
                out[-1] += f" {w['container']}."
            if "url" in w:
                out[-1] += f" <{w['url']}>"
            out += ["", f"Checked: {w.get('checked', 'no')}.", ""]
            used = [
                (n, r)
                for n, e in self.funcs.items()
                for r in e.get("refs", [])
                if r.get("work") == key
            ]
            if not used:
                out += ["No function uses this work.", ""]
            for n, r in used:
                state = STATE.get(r.get("read"), "not read").format(via=r.get("via", ""))
                out.append(f"- `{n}`: {r.get('role')}; {state}.")
            out.append("")
        out += ["## Gap list", ""]
        out += [f"- `{n}`: {why}" for n, why in sorted(self.gaps.items())] or ["No gaps."]
        return "\n".join(out) + "\n"


def main(argv: list[str]) -> int:
    """Run --check or --write; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    reg = Register(root)
    if "--write" in argv:
        for path, text in reg.expected().items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    if "--check" not in argv:
        print(__doc__)
        return 2
    faults = reg.check()
    for path, text in reg.expected().items():
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            faults.append(
                f"{path.relative_to(root)}: differs from the generated text; "
                "run python3 -I tools/bibliography.py --write"
            )
    for fault in faults:
        print(fault)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
