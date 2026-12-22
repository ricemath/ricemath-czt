Read the plan and permitted sources before implementation.
Add failing spiral transform tests from existing fixtures and mathematical properties.
Implement the transform with argument checks and finite-power checks.
Run focused tests and the project gate. Keep fixture data unchanged.
Added fixture, unit-circle, argument and overflow tests. The focused test fails because czt_spiral is not exported yet. Next implement the defining sum.
Implemented the defining sum, scaled inverse, finite checks and atomic output copy. Fixed a borrow conflict in the scratch-length error. Run focused tests and strict lint next.
The first four focused tests pass in 0.03 seconds. Fixed the test lint finding and added impulse checks for growing and shrinking spirals. The full offline gate is running.
Complete: five spiral tests pass in both float types. The offline gate passed all checks and ended with GATE GREEN. Fixtures and seed signatures are unchanged.
