Plan: build php FFI package, gen_php.py, tests, README, gate.sh. Start: read AGENTS/PLAN, java step in tools/gate.sh.
read all java refs; next: write gen_php.py, src, tests, gate, README
- 2026-12-27T23:30:16Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-a4acf4dbb5e8426c8b063ddbdf909ac7.md, php/src/declarations.h, tools/gen_php.py.
committed loader+classes; next Fftlog.php, tests, gate, README
wrapper works (smoke ok); writing tests php/tests/*.php, then gate.sh, README
tests+README+gate.sh written; running gate
final: gate green, committing
