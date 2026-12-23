--  The public structs of the crate, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Czt.Generic_Types with
    SPARK_Mode => Off  --  float arithmetic is not proved
is

   --  A complex number: the real part first.
   type Complex is record
      Re : Real;
      Im : Real;
   end record;

   Zero : constant Complex := (Re => 0.0, Im => 0.0);

   --  Exact variances and covariance of a complex linear output.
   type Variance is record
      Re  : Real;
      Im  : Real;
      Cov : Real;
   end record;

end Ricemath_Czt.Generic_Types;
