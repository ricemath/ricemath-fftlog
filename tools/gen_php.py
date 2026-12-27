"""Make php/src/declarations.h from the C header of the library."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_fftlog.h"
TARGET = ROOT / "php" / "src" / "declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_fftlog.h. Do not edit. */"
SKIP = ("#", "extern", "}")


def declarations(text: str) -> str:
    """Return the C declarations of the header with no preprocessor line."""
    lines = []
    for raw in text.splitlines():
        line = raw.rstrip()
        if not line or line.startswith(SKIP) or line.startswith("/*"):
            continue
        lines.append(line)
    seen: set[str] = set()
    for line in lines:
        if line.startswith("typedef") and line in seen:
            message = f"type declared two times: {line}"
            raise ValueError(message)
        seen.add(line)
    return NOTE + "\n" + "\n".join(lines) + "\n"


def main(args: list[str]) -> int:
    """Write the file, or with --check compare it and return 1 when it differs."""
    wanted = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in args:
        have = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if have != wanted:
            sys.stderr.write("php/src/declarations.h is out of date: run tools/gen_php.py\n")
            return 1
        return 0
    TARGET.write_text(wanted, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
