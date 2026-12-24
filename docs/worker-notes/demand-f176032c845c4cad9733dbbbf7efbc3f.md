Plan: cobol/ dir with copybooks, a COBOL test program calling the C static lib, README, gate step. Started.
- 2026-12-24T11:51:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f176032c845c4cad9733dbbbf7efbc3f.md.
f64 BY VALUE works with cobc 3.2 static call; f32 scalars by value and struct-by-value do not, so a C shim (cobol/src/rm_czt_cobol.c, pointer args) covers them; README names them. Next: copybooks, shim, tests, README, gate step.
test_binding.cob passes (780 checks, f64+f32+bad input vs C oracle). Next: test_fixtures.cob, example, README, gate step, check_pages absent.
fixtures+example done, committed. Next: gate step, README, other docs, TEXT cleanup
README, gate step, docs committed (other languages' Languages lines out of scope, left). Running full gate.
