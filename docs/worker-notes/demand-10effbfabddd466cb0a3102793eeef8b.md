Inspect the reported C# compiler output failure.
Check gate and build output paths before changing code.
Add a focused regression check if a repository defect is found.
Run the focused check and the project gate.
The C# projects use the default shared compiler. Add an evaluated-property regression test before disabling it.
Regression failed as expected: UseSharedCompilation was unset. Disable the shared compiler for all three C# projects.
All four NuGet workflow tests pass, including evaluated C# properties (1.74 seconds). The full gate is running.
The gate found a documentation lint in the new test. Add backticks around MSBuild and rerun the gate.
Rust lint and C checks pass. The gate has reached wasm and language binding checks.
C# build and format pass with zero warnings and errors. Direct and NuGet package replays both report CSHARP TESTS GREEN. Full gate continues.
Workspace Rust tests pass, including the regression. The gate has passed Perl and Excel and reached MATLAB checks.
The gate stopped at staticcheck: its default cache is outside writable storage. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target; no source change is needed.
With writable cache paths, the gate passes its early checks and C# builds again with zero warnings and errors.
The rerun passes workspace tests and all 79 unpacked-crate tests. Remaining language checks are running.
Writable caches resolve the staticcheck failure. Go staticcheck and golangci-lint pass; race tests and benchmarks are running.
Go race tests, benchmarks and cross builds pass. Ada build, format and lint pass; the proof check is running.
Ada proves all three checks and passes all 20 tests. The gate is now checking the Windows XLL.
Complete: the full gate exits zero with GATE GREEN. XLL harness passes 183 checks. The fix disables shared C# compilation; the regression evaluates all three projects. Only test cache environment paths were changed for this run.
