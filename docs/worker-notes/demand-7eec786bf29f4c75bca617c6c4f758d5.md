Read the plan and permitted sources before the numerical review.
Add tests for large phases, empty outputs, invalid inputs, and fractional round trips.
Generate all oracle values with the existing mpmath script.
Keep implementation files unchanged and retain any failing reproducer.
Run the focused verification suite and the declared gate.
- 2026-12-27T01:53:43Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-7eec786bf29f4c75bca617c6c4f758d5.md.
Confirmed the five numerical gaps in the current report; checked transform validation rules and found no API that returns Write.
Added sparse large-phase oracle replay, a 15-entry empty-output table, bounded edge trials, formatter failure evidence, and both-type round trips for all lengths 1 through 64. The first oracle replay runs before generation to prove the missing-data failure.
The missing-oracle test failed as expected; regeneration preserved upstream rows and all 61 focused tests passed in 2.36 seconds. Fixed new Rust and Python lint issues, strengthened valid fuzz trials, and documented the Write return-path limit.
Final focused suite passed: 61 tests, no ignored tests, 3.17 seconds. Workspace clippy, lint standard v1, bibliography, and generator lint passed. The gate has passed its initial checks and is continuing through the language packages.
- 2026-12-27T01:56:46Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7eec786bf29f4c75bca617c6c4f758d5.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
The full gate has passed WebAssembly, Python package, R, Fortran, COBOL, and Java checks; C# checks are running. No numerical implementation failure was found.
C# build, API tests, and NuGet replay passed. The gate is now running workspace Rust tests; all task changes remain within the four numerical files plus the required worker note.
Workspace Rust tests and all 61 SVERIF tests passed in the gate. Package replay failed because the selected TMPDIR put the unpacked crate inside the workspace. Retrying the unchanged gate with standard /tmp placement to remove that workspace nesting.
The retry with TMPDIR=/tmp has passed all checks through the C# build. The gate script and implementation remain unchanged; waiting for package replay and later checks.
The external temporary directory resolved package replay: 102 packaged-crate tests passed. Workspace tests, validation report comparison, and spec coverage passed; no_std checks are running.
The retry passed no_std tests, microcontroller compilation, documentation, Perl, and Excel checks. The gate is running Go next; numerical coverage remains fully passing.
Go formatting, static analysis, race tests, and benchmark checks passed with zero lint issues. Cross builds are running; waiting for the final gate result.
Go cross builds passed. Ada tools and warning-clean build passed; Ada formatting and remaining gate checks are running.
Ada formatting and static checks passed. SPARK proof generation is running in the unchanged gate; no further task edits are needed except final evidence.
All six SPARK checks were proved and all 20 Ada tests passed. XLL build and analysis passed; Wine reported a long socket path while starting its harness. Waiting for the harness result.
Final result: the unchanged full gate exited 0 with last line GATE GREEN using TMPDIR=/tmp and local caches. XLL and MATLAB checks passed. All requested numerical tests and generated rows are written; no implementation fault was found or fixed.
