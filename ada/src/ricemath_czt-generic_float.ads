--  The float helpers of the Rust Float trait (src/float.rs), for one float type.

with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Czt.Generic_Float with
    SPARK_Mode => Off  --  float arithmetic and libm functions are not proved
is

   --  The machine epsilon.
   function Epsilon return Real;

   --  The value nearest to V, a tie to even.
   function From_F64 (V : Long_Float) return Real;

   --  The value as Long_Float (exact).
   function To_F64 (X : Real) return Long_Float;

   --  True when X is neither infinite nor NaN.
   function Is_Finite (X : Real) return Boolean;

   --  The nearest integer, a tie away from 0.
   function Round (X : Real) return Real;

   type Sin_Cos_Result is record
      Sin : Real;
      Cos : Real;
   end record;

   --  The sine and the cosine, from Generic_Elementary_Functions.
   function Sin_Cos (X : Real) return Sin_Cos_Result;

private

   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

end Ricemath_Czt.Generic_Float;
