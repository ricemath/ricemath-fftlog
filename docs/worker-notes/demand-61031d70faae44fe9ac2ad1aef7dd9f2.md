Implement the Python number forms from the shared registry.
Read the repository plan and rules before code changes.
Start with failing coverage and dispatch tests, then generate the wrappers.
Run focused checks; leave the full gate to the merge tests.
The registry and C ratio entry points exist. Added failing coverage and dispatch tests; implement generated scalar dispatch next.
The focused runner treats Python paths as Rust filters and collected zero tests. Added a Node bridge for mw-test. C release build passed; resolving typed generated return values next.
Six number-form tests pass, including native f32 calls with NumPy. Generated wrappers pass strict mypy. Generator and lint-standard checks pass; running all affected Python modules and workspace clippy.
All affected Python modules pass through mw-test. Rust fmt and workspace clippy pass. Python ruff, strict mypy, page validation and generator freshness pass. Added mixed-input and ratio range edge cases.
Final checks passed: focused Python package tests, generator freshness, parts, page validation, ruff, strict mypy, cargo fmt and workspace clippy. Full tools/gate.sh is reserved for merge tests by the packet. Implementation and tests are complete.
