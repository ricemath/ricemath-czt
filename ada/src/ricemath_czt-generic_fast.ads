--  The chirp z-transform by Bluestein's method, with a private power-of-two
--  FFT (src/fast.rs and src/fft.rs).

with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
package Ricemath_Czt.Generic_Fast with
    SPARK_Mode => Off  --  float arithmetic and libm functions are not proved
is

   --  The length of the scratch array that Czt needs for N inputs and M
   --  outputs: twice the smallest power of two that is at least N + M - 1.
   --  The value is 0 (Rust: None) when N or M is 0, or when the length does
   --  not fit in Natural.
   function Czt_Scratch_Len (N, M : Natural) return Natural;

   --  The same transform as Czt_Direct, in the time of (n + m) log (n + m),
   --  by Bluestein's method:
   --    Output (k) = sum over n of X (n) e^(-2 pi i n (Start + k Step)).
   --  Start and Step are in cycles for each sample. The chirp phase k^2 Step
   --  is reduced modulo 2 in exact fixed-point numbers. Scratch needs at
   --  least Czt_Scratch_Len (X'Length, Output'Length) items; its content is
   --  not kept. An empty Output is valid and does nothing.
   --  Errors (checked in this order):
   --    Length        X is empty (x); Scratch is too short (scratch).
   --    Invalid_Input X is not finite (x); Start or Step is outside -1 .. 1.
   --    Overflow      the scratch length does not fit (czt).
   --  Output is unchanged on error.
   function Czt
     (X       : Types.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

   --  Transform many signals of the same length in one call. The rows lie
   --  one after the other in X, N samples in each row. X'Length is a
   --  positive multiple of N. With R input rows, Output'Length is a multiple
   --  of R, and each output row has M = Output'Length / R items. Scratch
   --  needs Czt_Scratch_Len (N, M) + N + M items for a nonempty output. Each
   --  row has the same bits as Czt. The kernel FFT is computed once.
   --  Errors: the rules of Czt. A bad row length names n (Invalid_Input),
   --  x or out (Length). Short scratch names scratch. A size that does not
   --  fit gives Overflow (czt_batch). Output is unchanged on error.
   function Czt_Batch
     (X       : Types.Complex_Array;
      N       : Natural;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

   --  The private radix-2 transform in place: e^(-2 pi i n k / len) when
   --  Forward, else its conjugate, with no scaling. A length that is not a
   --  power of two, or is below 2, changes nothing. It is public for tests.
   procedure Fft (Data : in out Types.Complex_Array; Forward : Boolean);

end Ricemath_Czt.Generic_Fast;
