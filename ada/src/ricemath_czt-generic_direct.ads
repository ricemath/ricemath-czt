--  The chirp z-transform on an arc of the unit circle, by its defining sum
--  (src/direct.rs).

with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
package Ricemath_Czt.Generic_Direct with
    SPARK_Mode => Off  --  float arithmetic and libm functions are not proved
is

   --  The spectrum of X at Output'Length frequencies that you choose, by the
   --  defining sum:
   --    Output (k) = sum over n of X (n) e^(-2 pi i n (Start + k Step)).
   --  Start and Step are in cycles for each sample. Start = 0 and
   --  Step = 1 / X'Length give the usual discrete Fourier transform. The
   --  work is X'Length * Output'Length.
   --  Errors (checked in this order):
   --    Length        X is empty (name x, expected 1, found 0).
   --    Invalid_Input X is not finite (x); Start is outside -1 .. 1 (start);
   --                  Step is outside -1 .. 1 (step). A NaN is outside.
   --  Output is unchanged on error.
   function Czt_Direct
     (X      : Types.Complex_Array;
      Start  : Real;
      Step   : Real;
      Output : in out Types.Complex_Array) return Outcome;

end Ricemath_Czt.Generic_Direct;
