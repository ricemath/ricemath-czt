Plan: cobol/ dir with copybooks, a COBOL test program calling the C static lib, README, gate step. Started.
- 2026-12-24T11:51:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f176032c845c4cad9733dbbbf7efbc3f.md.
f64 BY VALUE works with cobc 3.2 static call; f32 scalars by value and struct-by-value do not, so a C shim (cobol/src/rm_czt_cobol.c, pointer args) covers them; README names them. Next: copybooks, shim, tests, README, gate step.
test_binding.cob passes (780 checks, f64+f32+bad input vs C oracle). Next: test_fixtures.cob, example, README, gate step, check_pages absent.
fixtures+example done, committed. Next: gate step, README, other docs, TEXT cleanup
README, gate step, docs committed (other languages' Languages lines out of scope, left). Running full gate.
- 2026-12-24T11:56:47Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, cobol/build.sh, cobol/copy/RMCZTC32.cpy, cobol/copy/RMCZTC64.cpy, cobol/copy/RMCZTCON.cpy, cobol/copy/RMCZTDET.cpy, cobol/copy/RMCZTST.cpy, cobol/copy/RMCZTV32.cpy, cobol/copy/RMCZTV64.cpy.
- 2026-12-24T11:57:49Z launcher: no commit for 60 s; 487 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, cobol/build.sh, cobol/copy/RMCZTC32.cpy, cobol/copy/RMCZTC64.cpy, cobol/copy/RMCZTCON.cpy, cobol/copy/RMCZTDET.cpy, cobol/copy/RMCZTST.cpy, cobol/copy/RMCZTV32.cpy, cobol/copy/RMCZTV64.cpy.
- 2026-12-24T11:58:50Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, cobol/build.sh, cobol/copy/RMCZTC32.cpy, cobol/copy/RMCZTC64.cpy, cobol/copy/RMCZTCON.cpy, cobol/copy/RMCZTDET.cpy, cobol/copy/RMCZTST.cpy, cobol/copy/RMCZTV32.cpy, cobol/copy/RMCZTV64.cpy.
gate: cobc needed COB_CC=/usr/bin/gcc (conda gcc lacks gmp.h); fixed in build.sh; rerunning gate
