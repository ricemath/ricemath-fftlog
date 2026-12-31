Implement the Python number forms from the shared registry.
Read the repository plan and rules before code changes.
Start with failing coverage and dispatch tests, then generate the wrappers.
Run focused checks; leave the full gate to the merge tests.
The registry and C ratio entry points exist. Added failing coverage and dispatch tests; implement generated scalar dispatch next.
The focused runner treats Python paths as Rust filters and collected zero tests. Added a Node bridge for mw-test. C release build passed; resolving typed generated return values next.
