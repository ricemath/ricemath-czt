--  The replay of the fixture rows of czt, and the ports of the Rust tests of
--  src/direct.rs, src/fast.rs and src/fft.rs (tests/direct.rs,
--  tests/fast.rs), for one float type. Each procedure raises an AUnit
--  assertion error when a check fails.

with Ricemath_Czt.Generic_Band;
with Ricemath_Czt.Generic_Direct;
with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Spiral;
with Ricemath_Czt.Generic_Types;
with Ricemath_Czt.Generic_Uncertainty;
with Ricemath_Czt.Generic_Zoom;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
   with package Direct is new Ricemath_Czt.Generic_Direct (Real, Types, Help);
   with package Fast is new Ricemath_Czt.Generic_Fast (Real, Types, Help);
   with package Band is new
     Ricemath_Czt.Generic_Band (Real, Types, Help, Fast);
   with package Spiral is new Ricemath_Czt.Generic_Spiral (Real, Types, Help);
   with package Zoom is new
     Ricemath_Czt.Generic_Zoom (Real, Types, Help, Fast);
   with package Uncert is new
     Ricemath_Czt.Generic_Uncertainty (Real, Types, Help, Fast, Band, Zoom);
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

   --  Rust tests/spiral.rs: every czt_spiral row (limit 16 n (m + 1)).
   procedure Replay_Spiral;

   --  Rust tests/zoom.rs: every zoom_fft and band_frequencies row.
   procedure Replay_Zoom;

   --  Rust tests/spiral.rs: input rules, extremes, unit circle, impulses.
   procedure Spiral_Rules;

   --  Rust tests/zoom.rs: error rules, sine peaks, direct sums.
   procedure Zoom_Rules;

   --  Rust tests/extensions.rs: frft, frft_inverse and dtft_band.
   procedure Band_Rules;

   --  Rust tests/extensions.rs: variances, errors, amplitude and phase.
   procedure Uncertainty_Rules;

   --  The mpmath rows of tests/sverif/generated/fresh_points.tsv: the
   --  values, variances and phases of the extension functions.
   procedure Replay_Extensions;

end Czt_Transform_Tests;
