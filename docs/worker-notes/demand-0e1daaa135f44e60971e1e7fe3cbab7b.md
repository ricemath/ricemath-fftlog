PLAN.md confirms Ogata is an added function row. The notes folder was absent, so I created it.
Next I will inspect the generator, its generated-list inputs, exports, and the base-vs-head README delta.
The Rust generator already detects the callback and emits both Rust forms. The retained Python failure is a registry-to-C-binding mismatch; I will preserve Rust support and mark C binding omissions explicitly in its consumer.
I updated the C, Python, and wasm number-form generators to respect the documented callback boundary and regenerated their outputs. Next I will run only the named focused tests and generator checks, since whole-gate runs are disallowed here.
