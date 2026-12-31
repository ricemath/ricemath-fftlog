"""Check the code of each example of docs/pages/examples.md and write its expected output.

Usage: check_examples.py OUTDIR, or check_examples.py --guides OUTDIR [GUIDEDIR].
The gate steps run each example and compare its output with the page.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"
BLOCK = re.compile(
    r"<!-- example: (examples/(\w+)\.rs) -->\n```rust\n(.*?)\n```\n\n"
    r"Output:\n\n```text\n(.*?)\n```",
    re.DOTALL,
)


def main() -> None:
    """Check each example block and write NAME.expected for it."""
    out = pathlib.Path(sys.argv[1])
    blocks = BLOCK.findall(PAGE.read_text(encoding="utf-8"))
    if len(blocks) < 3:
        sys.exit(f"{PAGE.name}: needs at least 3 examples, found {len(blocks)}")
    for path, name, code, want in blocks:
        if (ROOT / path).read_text(encoding="utf-8").rstrip("\n") != code:
            sys.exit(f"{path}: the code on the page differs from the file")
        (out / f"{name}.expected").write_text(want + "\n", encoding="utf-8")
    print(f"examples: ok, {len(blocks)} examples")


def guides() -> None:
    """Extract each task guide's programs and shared expected output for the gate."""
    out = pathlib.Path(sys.argv[2])
    folder = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else ROOT / "docs/guide"
    index = (folder / "index.md").read_text(encoding="utf-8")
    names = re.findall(r"\]\(([a-z-]+\.md)\)", index)
    names = sorted(set(names) - {"numbers-with-an-uncertainty.md"})
    if len(names) < 4:
        sys.exit("guide index: needs at least four task guides")
    manifest = (
        '[package]\nname = "guide-examples"\nversion = "0.0.0"\nedition = "2024"\n'
        '[dependencies]\nricemath-fftlog = { path = ' + json.dumps(str(ROOT)) + " }\n"
        "[patch.crates-io]\nricemath-core = { path = "
        + json.dumps(str(ROOT / "vendor/generated/num-core")) + " }\n"
    )
    for name in names:
        page = (folder / name).read_text(encoding="utf-8")
        blocks = re.findall(r"^```(\w+)\n(.*?)\n```", page, re.MULTILINE | re.DOTALL)
        if [language for language, _ in blocks] != ["rust", "python", "text"]:
            sys.exit(f"{name}: needs one Rust, Python and expected output block, in that order")
        for (_, code), suffix in zip(blocks, ("rs", "py", "expected"), strict=True):
            (out / f"{pathlib.Path(name).stem}.{suffix}").write_text(code + "\n", encoding="utf-8")
        stem = pathlib.Path(name).stem
        manifest += f'[[bin]]\nname = "{stem}"\npath = "{stem}.rs"\n'
    (out / "Cargo.toml").write_text(manifest, encoding="utf-8")
    print(f"guide examples: extracted {len(names)} Rust and Python pairs")


if len(sys.argv) > 1 and sys.argv[1] == "--guides":
    guides()
else:
    main()
