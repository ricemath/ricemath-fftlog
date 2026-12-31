"""Check that decimal literals in the files of tools/exact_scope.txt are exact.

Rule: an exact number is a fraction of two integers (1.0 / 3.0), never rounded
decimal text. A decimal literal passes when its value is an integer or has a
power of two as denominator, or when it has a mark:
  // cited: SOURCE            a measured or fitted number, on its line
  // cited-begin: SOURCE ... // cited-end      the same for a block of lines
  // exact-ok: REASON         a tolerance or limit of an algorithm
  // exact-ok-begin: REASON ... // exact-ok-end   a table of constants
Only code before a line `#[cfg(test)]` is read. Comments and strings are not.
Use: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
IDENT = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
DIGITS = "0123456789"


class Scanner:
    """Walk Rust code once and collect decimal literals and line comments."""

    def __init__(self, text: str) -> None:
        """Keep the text and start at its first character."""
        self.t = text
        self.i = 0
        self.line = 1
        self.literals: list[tuple[int, str]] = []
        self.comments: dict[int, str] = {}

    def peek(self, k: int = 0) -> str:
        """Return the character k places ahead, or an empty text."""
        j = self.i + k
        return self.t[j] if j < len(self.t) else ""

    def advance(self, n: int = 1) -> None:
        """Move n characters and count the lines."""
        for _ in range(n):
            if self.peek() == "\n":
                self.line += 1
            self.i += 1

    def line_comment(self) -> None:
        """Read a // comment to the end of its line."""
        start = self.i + 2
        while self.peek() not in ("", "\n"):
            self.advance()
        self.comments[self.line] = self.t[start : self.i].lstrip("/!").strip()

    def block_comment(self) -> None:
        """Skip a block comment; block comments can be nested."""
        depth = 0
        while self.peek():
            pair = self.peek() + self.peek(1)
            if pair == "/*":
                depth += 1
                self.advance(2)
            elif pair == "*/":
                depth -= 1
                self.advance(2)
                if depth == 0:
                    return
            else:
                self.advance()

    def string(self) -> None:
        """Skip a string literal with escapes; the quote is at the cursor."""
        self.advance()
        while self.peek() and self.peek() != '"':
            self.advance(2 if self.peek() == "\\" else 1)
        self.advance()

    def raw_string(self) -> bool:
        """Skip a raw string when one starts here; tell if it did."""
        j = self.i + 1 if self.peek() == "r" else self.i + 2
        hashes = 0
        while j < len(self.t) and self.t[j] == "#":
            hashes += 1
            j += 1
        if j >= len(self.t) or self.t[j] != '"':
            return False
        end = self.t.find('"' + "#" * hashes, j + 1)
        stop = len(self.t) if end < 0 else end + 1 + hashes
        self.advance(stop - self.i)
        return True

    def quote(self) -> None:
        """Skip a character literal; a lifetime is left alone."""
        if self.peek(1) == "\\":
            end = self.t.find("'", self.i + 3)
            self.advance((end if end >= 0 else len(self.t)) + 1 - self.i)
        elif self.peek(2) == "'":
            self.advance(3)
        else:
            self.advance()

    def number(self) -> None:
        """Read a number token and keep it when it is a decimal literal."""
        prev = self.t[self.i - 1] if self.i else ""
        before = self.t[self.i - 2] if self.i > 1 else ""
        if prev == "." and before != ".":
            while self.peek() in DIGITS and self.peek():
                self.advance()
            return
        if self.peek() == "0" and self.peek(1) in ("x", "o", "b") and self.peek(1):
            while self.peek() and self.peek() in IDENT:
                self.advance()
            return
        start, line = self.i, self.line
        is_float = self.digits_part()
        suffix = self.suffix()
        if is_float or suffix in ("f32", "f64"):
            self.literals.append((line, self.t[start : self.i]))

    def digits_part(self) -> bool:
        """Read digits, fraction and exponent; tell if a point or exponent was seen."""
        seen = False
        self.skip_digits()
        nxt = self.peek(1)
        if self.peek() == "." and nxt != "." and (nxt in DIGITS or nxt not in IDENT):
            seen = True
            self.advance()
            self.skip_digits()
        if self.peek() in ("e", "E") and self.peek():
            sign = 1 if self.peek(1) in ("+", "-") else 0
            if self.peek(1 + sign) in DIGITS and self.peek(1 + sign):
                seen = True
                self.advance(1 + sign)
                self.skip_digits()
        return seen

    def skip_digits(self) -> None:
        """Skip digits and separators."""
        while self.peek() and self.peek() in DIGITS + "_":
            self.advance()

    def suffix(self) -> str:
        """Read a type suffix and return it without separators."""
        start = self.i
        while self.peek() and self.peek() in IDENT:
            self.advance()
        return self.t[start : self.i].lstrip("_")

    def run(self) -> None:
        """Scan the whole text."""
        while self.peek():
            self.step()

    def step(self) -> None:
        """Handle one token or character."""
        c, pair = self.peek(), self.peek() + self.peek(1)
        prev_ident = self.i > 0 and self.t[self.i - 1] in IDENT
        if pair == "//":
            self.line_comment()
        elif pair == "/*":
            self.block_comment()
        elif c == '"':
            self.string()
        elif c in ("r", "b") and not prev_ident and self.raw_or_byte():
            return
        elif c == "'":
            self.quote()
        elif c in DIGITS and not prev_ident:
            self.number()
        elif c in IDENT:
            while self.peek() and self.peek() in IDENT:
                self.advance()
        else:
            self.advance()

    def raw_or_byte(self) -> bool:
        """Skip a raw or byte string that starts here; tell if it did."""
        if self.peek() == "b" and self.peek(1) == '"':
            self.advance()
            self.string()
            return True
        if self.peek() == "b" and self.peek(1) == "r":
            return self.raw_string()
        if self.peek() == "r":
            return self.raw_string()
        return False


def value(literal: str) -> Fraction:
    """Return the exact decimal value of a literal text."""
    text = literal.replace("_", "")
    for suf in ("f32", "f64"):
        text = text.removesuffix(suf)
    if text.endswith("."):
        text += "0"
    text = text.replace(".e", ".0e").replace(".E", ".0E")
    return Fraction(text)


def is_exact(literal: str) -> bool:
    """Tell if the value is an integer or has a power of two as denominator."""
    den = value(literal).denominator
    return den & (den - 1) == 0


def parse_marks(comments: dict[int, str], name: str) -> tuple[set[int], list[str]]:
    """Return the lines that a mark covers and the errors of empty marks."""
    covered: set[int] = set()
    errors: list[str] = []
    is_open: set[str] = set()
    last = max(comments, default=0)
    for line in range(1, last + 1):
        text = comments.get(line, "")
        for kind in ("cited", "exact-ok"):
            if text.startswith(kind + "-begin:"):
                is_open.add(kind)
                if not text.split(":", 1)[1].strip():
                    errors.append(f"{name}:{line}: mark {kind}-begin has no text")
            elif text == kind + "-end" or text.startswith(kind + "-end "):
                covered.add(line)
                is_open.discard(kind)
            elif text.startswith(kind + ":"):
                covered.add(line)
                if not text.split(":", 1)[1].strip():
                    errors.append(f"{name}:{line}: mark {kind} has no text")
            if kind in is_open:
                covered.add(line)
    return covered, errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the code of one file."""
    lines = text.split("\n")
    for k, row in enumerate(lines):
        if row.strip() == "#[cfg(test)]":
            text = "\n".join(lines[:k])
            break
    scan = Scanner(text)
    scan.run()
    covered, errors = parse_marks(scan.comments, name)
    for line, literal in scan.literals:
        if line not in covered and not is_exact(literal):
            errors.append(f"{name}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


PASS_CASES = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0",
    "1..2",
    "1.max(2)",
    "3u8",
    'let s = "0.1";',
    "// 0.1",
    "/* a /* 0.1 */ 0.2 */ 1",
    'let s = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "x\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
]
FAIL_CASES = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the cases in memory; return the exit code."""
    bad = 0
    for case in PASS_CASES:
        if check_text("t.rs", case):
            print(f"self-test: should pass: {case!r}")
            bad += 1
    for case in FAIL_CASES:
        if not check_text("t.rs", case):
            print(f"self-test: should fail: {case!r}")
            bad += 1
    msg = check_text("t.rs", "a\n0.3333333333333333")
    if msg != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        print(f"self-test: wrong message {msg!r}")
        bad += 1
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the files of the scope."""
    if "--self-test" in argv:
        return self_test()
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").split("\n"):
        path = raw.strip()
        if not path:
            continue
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
