Run notes: fix perlcritic findings of the review (die->croak, 1; at end of 02-part2.t, arg unpacking in FFI.pm/Error.pm), run perltidy in place.
Also fixed a /x regex in the POD test (space in =head2 pattern).
perlcritic, perltidy and podchecker are clean for all perl/ files.
FFI::Platypus and the C library are not installed here, so prove could not run; the gate must run it.
