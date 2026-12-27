I will inspect NOTICE, crate metadata, and existing packaging commands in the assigned paths.
I will add a deterministic notice checker from the task text and run its write mode.
I will wire the check into the gate and package NOTICE where wheel, npm, and C archive are built.
I will run focused checks and the project gate if the available offline environment supports them.
The notice generator found only libm 0.2.16 and rendered its MIT text; the NOTICE header now points readers to that section.
I added wheel staging and byte checks, npm package inclusion checks, C archive comparisons, and the gate freshness check; next I will run focused checks.
The actual wheel contract passes, including byte equality for all three notices. The npm build reached its dry-pack check but npm's default cache is read-only; I will rerun with a cache under /tmp, then run the gate.
Ruff found one long argument-list line in the new tool; I wrapped it and the standard lint check now passes with no new baseline entry. The npm dry pack passes with a writable temporary cache; I am rerunning the gate.
The gate exposed that npm pack used a read-only default cache in this runner even though a manual run passed with /tmp. I changed the package test to give npm a fresh temporary cache, so the gate is self-contained on this runner.
The gate has passed Python, wasm, R, Fortran, COBOL, and Java checks after the temporary npm cache fix; the C# package and remaining language steps are running.
- 2026-12-27T05:21:16Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/platform-wheels.yml, NOTICE, docs/worker-notes/demand-b01e6bff1cd64a5bb5c647804da4fc23.md, go/NOTICE, python/NOTICE, python/pyproject.toml, python/tests/test_wheel_contract.py, tools/gate.sh, tools/third_party_notices.py, wasm/build.sh, wasm/js/NOTICE.
- 2026-12-27T05:22:17Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/platform-wheels.yml, NOTICE, docs/worker-notes/demand-b01e6bff1cd64a5bb5c647804da4fc23.md, go/NOTICE, python/NOTICE, python/pyproject.toml, python/tests/test_wheel_contract.py, tools/gate.sh, tools/third_party_notices.py, wasm/build.sh, wasm/js/NOTICE.
