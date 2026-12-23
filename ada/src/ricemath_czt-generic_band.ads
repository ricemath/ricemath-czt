--  Fractional Fourier sums and bands in cycles per sample (src/band.rs).

with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
   with package Fast is new Ricemath_Czt.Generic_Fast (Real, Types, Help);
package Ricemath_Czt.Generic_Band with
    SPARK_Mode => Off  --  float arithmetic is not proved
is

   --  A length as a Long_Float (Rust: count).
   function Count (N : Natural) return Long_Float;

   --  The sum  Output (k) = sum over j of X (j) e^(-2 pi i j k Alpha),
   --  Alpha in cycles for each sample. Alpha = 1 / X'Length gives the DFT.
   --  This is Czt with Start = 0 and Step = Alpha.
   --  Errors: Invalid_Input alpha (outside -1 .. 1, or NaN), then the rules
   --  of Czt. Output is unchanged on error.
   function Frft
     (X       : Types.Complex_Array;
      Alpha   : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

   --  The inverse of Frft at Alpha = 1 / N, with the factor 1 / N.
   --  Errors: Length out (X'Length expected), then the rules of Czt.
   --  Output is unchanged on error.
   function Frft_Inverse
     (X       : Types.Complex_Array;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

   --  The sum  Output (k) = sum over j of X (j) e^(-2 pi i j (Start + k Step))
   --  for complex samples. Start and Step are in cycles for each sample.
   --  Scratch needs X'Length + Czt_Scratch_Len (X'Length, Output'Length)
   --  items. An empty Output checks X, then does nothing.
   --  Errors: Length x or scratch; Invalid_Input x, start or step;
   --  Overflow dtft_band. Output is unchanged on error.
   function Dtft_Band
     (X       : Types.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

   --  The same sum for real samples.
   function Dtft_Band_Real
     (X       : Types.Real_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome;

end Ricemath_Czt.Generic_Band;
