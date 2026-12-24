"""Check the spec files of the public functions (Python standard library only).

Run: python3 -I tools/check_specs.py
Fails when a public function of the listed modules is in no spec, when a spec names a
function that does not exist, when a key is missing, or when a test file does not exist.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = [
    "coefficient", "complex", "gamma", "grid", "mellin",
    "ogata", "spherical", "transform", "uncertainty",
]
KEYS = [
    "name", "module", "status", "functions", "signatures", "summary",
    "fixture", "formula", "range_note", "citations", "validation", "types",
]


def public_functions(module: str) -> set[str]:
    """The names of the `pub fn` items of one source module."""
    text = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
    return set(re.findall(r"^\s*pub (?:const )?fn (\w+)", text, re.M))


def parse(path: Path) -> tuple[dict[str, list[str]], list[str]]:
    """Split a spec into its top-level keys with their lines."""
    keys: dict[str, list[str]] = {}
    faults: list[str] = []
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        match = re.match(r"^([a-z_]+):(.*)$", line)
        if match:
            current = match.group(1)
            keys[current] = [match.group(2).strip()]
        elif current is not None:
            keys[current].append(line)
    if not keys:
        faults.append(f"{path.name}: empty spec")
    return keys, faults


def main() -> int:
    """Return 0 when every spec and every public function agree."""
    faults: list[str] = []
    covered: dict[str, set[str]] = {m: set() for m in MODULES}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    if not specs:
        faults.append("spec/: no spec file")
    for path in specs:
        keys, bad = parse(path)
        faults += bad
        for key in KEYS:
            if key not in keys:
                faults.append(f"{path.name}: missing key {key}")
        module = keys.get("module", [""])[0].removeprefix("src/").removesuffix(".rs")
        if module not in covered:
            faults.append(f"{path.name}: module {module!r} is not one of the checked modules")
            continue
        names = [
            line.strip()[2:].strip()
            for line in keys.get("functions", [])[1:]
            if line.strip().startswith("- ")
        ]
        if not names:
            faults.append(f"{path.name}: no function listed")
        existing = public_functions(module)
        for name in names:
            if name not in existing:
                faults.append(f"{path.name}: function {name} does not exist in {module}.rs")
            covered[module].add(name)
        for line in keys.get("validation", []):
            test = re.match(r"^\s+test:\s*(\S+)\s*$", line)
            if test and not (ROOT / test.group(1)).is_file():
                faults.append(f"{path.name}: test file {test.group(1)} does not exist")
        fixture = keys.get("fixture", [""])[0].strip('"')
        if fixture != "none" and not (ROOT / fixture.split()[0]).is_file():
            faults.append(f"{path.name}: fixture file {fixture.split()[0]} does not exist")
    for module in MODULES:
        for name in sorted(public_functions(module) - covered[module]):
            faults.append(f"{module}.rs: public function {name} is in no spec")
    for fault in faults:
        print("check_specs: " + fault)
    if not faults:
        print(f"check_specs: ok, {len(specs)} spec files")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
