Read the repository plan and rules before the change.
Check the existing plain words page and its checker.
Fix the two reported lint findings without changing behavior.
Run focused checks. Leave the full gate to merge tests.
Reproduced both lint findings and fixed them. Refurb passes. The wrapper collected no tests for the Python path; use the existing Rust test file next.
The checker passes for 16 pages, including its negative self-tests. Refurb and diff whitespace checks pass. The focused wrapper collected zero Rust tests; direct execution of the added gate step passes. The full gate remains for merge tests.
Finished the two requested lint edits. The page, checker and gate step are present. No full gate was run.
