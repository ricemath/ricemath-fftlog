Inspect the reported C# compiler output failure.
Check gate and build output paths before changing code.
Add a focused regression check if a repository defect is found.
Run the focused check and the project gate.
The C# projects use the default shared compiler. Add an evaluated-property regression test before disabling it.
Regression failed as expected: UseSharedCompilation was unset. Disable the shared compiler for all three C# projects.
All four NuGet workflow tests pass, including evaluated C# properties (1.74 seconds). The full gate is running.
The gate found a documentation lint in the new test. Add backticks around MSBuild and rerun the gate.
Rust lint and C checks pass. The gate has reached wasm and language binding checks.
