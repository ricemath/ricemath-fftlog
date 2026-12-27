Inspect the reported C# compiler output failure.
Check gate and build output paths before changing code.
Add a focused regression check if a repository defect is found.
Run the focused check and the project gate.
The C# projects use the default shared compiler. Add an evaluated-property regression test before disabling it.
Regression failed as expected: UseSharedCompilation was unset. Disable the shared compiler for all three C# projects.
