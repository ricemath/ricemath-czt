I will inspect the package manifest and its build or generator path.
I will add the repository metadata and a focused check for required fields.
I will run focused project checks that do not invoke the full gate.
This task needs only package metadata and a small validation test.
The gate-integrated basics self-test passes. Direct field checks pass for valid and missing URL/directory cases.
The full basics check reports existing broken links caused by absent joined files; full gate is prohibited for this run.
