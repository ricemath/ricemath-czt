Plan: exclude repo-reading tests from Cargo include; add gate package-test step; update platform-tests.yml; add capi test. (turn 2)
Cargo include done, missing_name.rs split. Next: gate step, workflows, capi test, changelog
gate step works (41 tests). next: aarch64 check, platform-tests.yml, capi test, changelog
- 2026-12-26T15:23:30Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/package_workflow.rs, docs/sources/ci-template/ci-template.md, docs/worker-notes/demand-ab12edbe76294e89adc0daa8ef56d8c4.md, tests/coverage_excel_xll.rs, tests/missing_name.rs, tools/gate.sh.
all edits done; running gate
- 2026-12-26T15:25:32Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/platform-tests.yml, CHANGELOG.md, Cargo.toml, capi/tests/package_workflow.rs, docs/sources/ci-template/ci-template.md, docs/worker-notes/demand-ab12edbe76294e89adc0daa8ef56d8c4.md, tests/coverage_excel_xll.rs, tests/missing_name.rs, tools/gate.sh.
