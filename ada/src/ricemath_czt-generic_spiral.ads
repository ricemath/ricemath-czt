--  The chirp z-transform on a spiral of the complex plane (src/spiral.rs).

with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
package Ricemath_Czt.Generic_Spiral with
    SPARK_Mode => Off  --  float arithmetic is not proved
is

   --  The spectrum of X at points along a spiral of the complex plane:
   --    Output (k) = sum over n of X (n) a^(-n) w^(k n),  z_k = a w^(-k).
   --  The defining sum is used, in X'Length * Output'Length time. Scratch
   --  needs at least Output'Length items; its content is not kept. An empty
   --  Output is valid. Powers of w^k / a come by repeated multiplication.
   --  The units are those of X. Roundoff grows with n (k + 1) epsilon times
   --  the sum of the absolute term sizes.
   --  Errors (checked in this order):
   --    Length        X is empty (x).
   --    Invalid_Input X is not finite (x); A or W is not finite or is zero
   --                  (a, then w).
   --    Length        Scratch is too short (scratch).
   --    Overflow      a needed inverse, power, term or sum is not finite
   --                  (czt_spiral).
   --  Output is unchanged on error.
   function Czt_Spiral
     (X       : Types.Complex_Array;
      A       : Types.Complex;
      W       : Types.Complex;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

end Ricemath_Czt.Generic_Spiral;
