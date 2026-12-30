"""Compile and run each complete C program of docs/c-api.md; compare its output.

Usage: check_c_page.py LIBRARY_DIR
A complete program is a `c` block with `int main`. The `text` block after it is its output.
The step fails when the page has no complete program.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```c\n(.*?)```\s*\n\s*Output:\s*\n\s*```text\n(.*?)```", re.DOTALL)
FLAGS = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"]


def programs(text: str) -> list[tuple[str, str]]:
    """Return each complete program with its output block."""
    return [(code, out) for code, out in BLOCK.findall(text) if "int main" in code]


def run(library: Path, code: str, expected: str, work: Path, index: int) -> str:
    """Build and run one program; return an error text or an empty string."""
    source, binary = work / f"p{index}.c", work / f"p{index}"
    source.write_text(code, encoding="utf-8")
    command = ["cc", *FLAGS, f"-I{ROOT / 'capi/include'}", str(source), f"-L{library}"]
    command += ["-lricemath_fftlog_capi", "-lm", f"-Wl,-rpath,{library}", "-o", str(binary)]
    built = subprocess.run(command, capture_output=True, text=True, check=False)  # noqa: S603
    if built.returncode:
        return f"program {index}: build failed: {built.stderr}"
    done = subprocess.run([str(binary)], capture_output=True, text=True, check=False)  # noqa: S603
    if done.returncode or done.stdout != expected:
        return f"program {index}: status {done.returncode}, output {done.stdout!r} != {expected!r}"
    return ""


def main() -> None:
    """Check each program of the page."""
    found = programs((ROOT / "docs/c-api.md").read_text(encoding="utf-8"))
    if not found:
        sys.exit("docs/c-api.md has no complete C program")
    with tempfile.TemporaryDirectory() as tmp:
        errors = [run(Path(sys.argv[1]), c, o, Path(tmp), i) for i, (c, o) in enumerate(found)]
    errors = [e for e in errors if e]
    if errors:
        sys.exit("\n".join(errors))
    print(f"c page: good, {len(found)} programs")


if __name__ == "__main__":
    main()
