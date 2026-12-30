# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, for example `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`. A ref is `{ work, locator, read, via, role }`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A work that nobody read has `read = "none"` and `locator = "missing"`.
- `kind` is one of: `published` (a correlation or standard), `textbook`, `derived` (this repository derives it), `definition` (a definition or simple helper), `algorithm`, `constants`, `same-as` (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` lists the names at the start; it only gets shorter.

## Complete

A function is complete when it is `definition` or `derived`, with the definition or a full derivation in its section; or another kind with a ref that has a locator and `read` direct or via; or `same-as` a complete function. Fitted coefficients cannot be derived.

## Tool

- `python3 -I tools/bibliography.py --write` makes the `# References` part of each function's rustdoc and a `Sources` line for each function in `docs/pages/functions.md`. It and `--check` also write `works.bib` and `docs/pages/bibliography.md`, which are not in git and are not compared.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, when an entry is missing, a complete function is in the gap list, a gap is not in `first-gaps.txt`, a name is not in `src/`, a ref names no work, `via` or a heading is missing, a direct or via ref has no locator, a spec `work:` key says more than the register, or a generated file differs.
- The gate runs `--check`. The tests are in `tests/bibliography.rs`, with small samples in `tests/bibliography/`.
