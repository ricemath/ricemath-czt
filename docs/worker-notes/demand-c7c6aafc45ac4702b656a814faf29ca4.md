Audit the numeric tolerance and independent reference evidence.
Expand the fresh oracle checks to the required coverage without fixture changes.
Run bounded mutations in target and time release test binaries.
Run the declared gate and record measured results in the report.
The base has 42 rows and accepts three per function; raised the assertion first to expose the coverage failure.
Expanded generated inputs for 14 numeric functions and both precisions; fixed initial replay signature errors. Next verify lint, isolated mutations, and release timings.
The new oracle has 280 rows. Stronger tests exposed missing batch scratch in the harness; corrected it without changing implementation. The first gate reached Clippy and caught helper size and unused fixture reader issues, now corrected.
All 58 focused tests passed. Clippy rejected the unknown-function assertion; restored the prior empty-result fallback. Full gate, release binary timings, and three isolated formula mutations are running.
All three isolated formula mutations were detected. All 26 release test binaries passed under 0.66 s; all 58 SVERIF tests passed alone under 0.083 s. Writing the tolerance and independent-reference audit while the gate runs.
- 2026-12-27T01:59:37Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c7c6aafc45ac4702b656a814faf29ca4.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
The report now records tolerance rules and independent references. It retains D7.3 and D7.10 policy gaps rather than claiming that local regression budgets are spec bounds or wrapper bit checks are independent algorithms.
The gate reproduced the existing extracted-package workspace failure with local TMPDIR. Added an empty workspace only to the extracted test manifest in the gate harness; implementation and package source stay unchanged. Rerunning the full gate.
Regeneration was byte-identical. Refined inverse oracle scaling to remain at 50 digits until serialization; corrected two audit formula descriptions. Gate retry is passing the repeated binding checks so far.
The final 50-digit inverse oracle passes all 58 release SVERIF tests in 0.07 s. Scope validation confirms that only the permitted audit files, gate test harness, and required notes differ from the base.
Gate retry passed C# assembly checks and is testing the NuGet package. Waiting for the package workspace correction and remaining language checks; no further implementation changes are needed.
The corrected gate package replay passed 99 tests. no_std, docs, microcontroller build, and all Perl checks also passed; the gate is now checking Excel and the remaining language surfaces.
Excel passed all 28 Node tests and its build. The isolated extracted-package test also passed independently. The full gate is now running Go, followed by Ada, XLL, and MATLAB.
Go lint, race tests, and single-iteration benchmarks passed. The gate is running cross builds before the required Ada and Windows XLL checks.
All Go cross builds passed. Ada tools are present and the warning-as-error build has started; keeping the completed audit files unchanged while the gate proceeds.
Ada build, formatting, and lint passed. The gate is running GNATprove level 2; no new source or test failures have appeared.
Ada passed all 20 AUnit tests and all six GNATprove checks. The Windows XLL cross build passed; its lint and Wine harness precede the final MATLAB checks.
Finished: full gate exited 0 with GATE GREEN; all criteria have measured evidence in the report. All implementation and protected fixture files remain unchanged.
