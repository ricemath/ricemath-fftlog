Plan: fix binfmt version read (2>&1) in CI step, add gate test with docker stand-ins, fix smoke.c for Windows via CreateThread, run tools/gate.sh.
- binfmt step fixed (2>&1); tests/binfmt_version.rs added. Next: smoke.c Windows helpers, CHANGELOG, run cargo test.
- smoke.c Windows helpers done; CHANGELOG done. Next: gate.
- 2026-12-26T18:03:10Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
- 2026-12-26T18:04:11Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
- gate failed: unpacked package lacks .github; excluded tests/binfmt_version.rs in Cargo.toml include. Rerunning gate.
- 2026-12-26T18:06:12Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
- 2026-12-26T18:07:13Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
- 2026-12-26T18:08:14Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
- 2026-12-26T18:09:15Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/smoke.c, docs/worker-notes/demand-3867550acf8f44ddbdb1b93bf4ca08d0.md, tests/binfmt_version.rs.
