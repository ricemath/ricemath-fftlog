"""Run each example of docs/pages/examples.md and compare its code and output with the page."""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"
BLOCK = re.compile(
    r"<!-- example: (examples/(\w+)\.rs) -->\n```rust\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)\n```",
    re.S,
)


def main() -> None:
    """Check each example block."""
    blocks = BLOCK.findall(PAGE.read_text(encoding="utf-8"))
    if len(blocks) < 3:
        sys.exit(f"{PAGE.name}: needs at least 3 examples, found {len(blocks)}")
    for path, name, code, want in blocks:
        if (ROOT / path).read_text(encoding="utf-8").rstrip("\n") != code:
            sys.exit(f"{path}: the code on the page differs from the file")
        run = subprocess.run(
            ["cargo", "run", "--offline", "--locked", "--quiet", "--example", name],
            cwd=ROOT, capture_output=True, text=True, check=False,
        )
        if run.returncode != 0 or run.stdout.rstrip("\n") != want:
            sys.exit(f"{path}: output differs from the page:\n{run.stdout}{run.stderr}")
    print(f"examples: ok, {len(blocks)} examples")


main()
