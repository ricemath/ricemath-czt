--  The replay of the fixture rows of czt, and the ports of the Rust tests of
--  src/direct.rs, src/fast.rs and src/fft.rs (tests/direct.rs,
--  tests/fast.rs), for one float type. Each procedure raises an AUnit
--  assertion error when a check fails.

with Ricemath_Czt.Generic_Direct;
with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
   with package Direct is new Ricemath_Czt.Generic_Direct (Real, Types, Help);
   with package Fast is new Ricemath_Czt.Generic_Fast (Real, Types, Help);
package Czt_Transform_Tests is

   --  Every czt row, through Czt_Direct (limit factor 8).
   procedure Replay_Direct;

   --  Every czt row, through Czt (limit factor 16).
   procedure Replay_Czt;

   --  The input rules and the error values of both functions.
   procedure Input_Rules;

   --  Czt_Batch gives the bits of Czt for each row, and its errors.
   procedure Batch_Rules;

   --  Czt agrees with Czt_Direct for the lengths 1 to 70 (1e-11), and keeps
   --  the phase for n = 4096 (1e-9). For Long_Float only.
   procedure Agrees_With_Direct;

   --  Fft gives the bits of the first Rust FFT (the one without a table).
   procedure Fft_Matches_Old_Fft;

end Czt_Transform_Tests;
