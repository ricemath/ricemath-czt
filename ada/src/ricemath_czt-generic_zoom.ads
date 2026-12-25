--  Transforms and sample frequencies for a band of a real signal
--  (src/zoom.rs).

with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
   with package Fast is new Ricemath_Czt.Generic_Fast (Real, Types, Help);
package Ricemath_Czt.Generic_Zoom with
    SPARK_Mode => Off  --  float arithmetic is not proved
is

   --  The number of equal intervals of a grid of M points. One output always
   --  samples Low, so the result is at least 1.
   function Intervals (M : Natural; Include_High : Boolean) return Long_Float;

   --  The equally spaced frequencies from Low towards High, in one unit
   --  (for example hertz):
   --    Output (k) = Low + (High - Low) k / d,
   --  with d = m - 1 when Include_High, else d = m (at least 1). The last
   --  output is exactly High when Include_High and m > 1. An empty Output
   --  does nothing. Low and High are finite, and 0 <= Low < High.
   --  Errors: Invalid_Input low (not finite, or negative), then high (not
   --  finite, or not above Low). Output is unchanged on error.
   function Band_Frequencies
     (Low          : Real;
      High         : Real;
      Include_High : Boolean;
      Output       : in out Types.Real_Array) return Outcome;

   --  The spectrum of the real signal X at the frequencies of
   --  Band_Frequencies:
   --    Output (k) = sum over n of X (n) e^(-2 pi i n f (k) / Rate).
   --  Low, High and Rate have the same unit, and 0 <= Low < High <= Rate.
   --  Scratch needs X'Length + Czt_Scratch_Len (X'Length, Output'Length)
   --  items for a nonempty Output; its content is not kept.
   --  Errors (in this order): Invalid_Input low, high, rate (not finite or
   --  not positive), high (above rate); Length x (empty); Invalid_Input x
   --  (not finite); Overflow zoom_fft; Length scratch.
   --  Output is unchanged on error.
   function Zoom_Fft
     (X            : Types.Real_Array;
      Low          : Real;
      High         : Real;
      Rate         : Real;
      Include_High : Boolean;
      Output       : in out Types.Complex_Array;
      Scratch      : in out Types.Complex_Array) return Outcome;

end Ricemath_Czt.Generic_Zoom;
