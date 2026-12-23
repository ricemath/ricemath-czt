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

   type Complex_Array is array (Natural range <>) of Complex;
   type Real_Array is array (Natural range <>) of Real;

   --  The same operations and order as the Rust impls of Add, Sub and Mul.
   function "+" (A, B : Complex) return Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "-" (A, B : Complex) return Complex
   is (Re => A.Re - B.Re, Im => A.Im - B.Im);

   function "*" (A, B : Complex) return Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   --  Exact variances and covariance of a complex linear output.
   type Variance is record
      Re  : Real;
      Im  : Real;
      Cov : Real;
   end record;

   type Variance_Array is array (Natural range <>) of Variance;

end Ricemath_Czt.Generic_Types;
