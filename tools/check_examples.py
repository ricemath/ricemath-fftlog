"""Check the code of each example of docs/pages/examples.md and write its expected output.

Usage: check_examples.py OUTDIR. The gate step runs each example and compares.
"""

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


main()
