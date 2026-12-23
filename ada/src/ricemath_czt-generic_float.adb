package body Ricemath_Czt.Generic_Float
  with SPARK_Mode => Off
is

   function Epsilon return Real
   is (Real (2.0)**(1 - Real'Machine_Mantissa));

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   --  Both tests are false for a NaN.
   function Is_Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Round (X : Real) return Real
   is (Real'Rounding (X));

   function Sin_Cos (X : Real) return Sin_Cos_Result
   is (Sin => Functions.Sin (X), Cos => Functions.Cos (X));

end Ricemath_Czt.Generic_Float;
