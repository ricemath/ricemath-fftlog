Plan: check vendor num-core, add dep+patch, src/number.rs, lib.rs export, run gate. Notes appended per minute.
min1: read vendor (present, SNAPSHOT ok). Error has InvalidInput/Overflow, no invalid/no_result -> adapt. Next: Cargo patch, number.rs, lib.rs.
min3: wrote src/number.rs, lib.rs edits. next: cargo build offline/test
min5: fmt done; running gate
min8: dead-code fixed via typed const KEEP in number.rs (warnings gone)
min11: baseline.d number-types.txt = 2 (cfg_attr expect + rounded expect); CHANGELOG part added. running gate
- 2026-12-30T21:41:20Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/cpan.yml, .github/workflows/maven.yml, AGENTS.md, CHANGELOG.d/lint-script-for-each-language.md, CHANGELOG.d/number-types.md, CHANGELOG.d/release-workflows-run-to-their-end.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-be70bed880fa47109f7adac8c5ae8c64.md, src/lib.rs, src/number.rs, tests/lint/lint_script_test.sh.
- 2026-12-30T21:42:21Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/cpan.yml, .github/workflows/maven.yml, AGENTS.md, CHANGELOG.d/lint-script-for-each-language.md, CHANGELOG.d/number-types.md, CHANGELOG.d/release-workflows-run-to-their-end.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-be70bed880fa47109f7adac8c5ae8c64.md, src/lib.rs, src/number.rs, tests/lint/lint_script_test.sh.
