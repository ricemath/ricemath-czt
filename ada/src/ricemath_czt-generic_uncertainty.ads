--  Exact propagation for independent sample components through Fourier
--  sums (src/uncertainty.rs).

with Ricemath_Czt.Generic_Band;
with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Types;
with Ricemath_Czt.Generic_Zoom;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Czt.Generic_Types (Real);
   with package Help is new Ricemath_Czt.Generic_Float (Real);
   with package Fast is new Ricemath_Czt.Generic_Fast (Real, Types, Help);
   with package Band is new
     Ricemath_Czt.Generic_Band (Real, Types, Help, Fast);
   with package Zoom is new
     Ricemath_Czt.Generic_Zoom (Real, Types, Help, Fast);
package Ricemath_Czt.Generic_Uncertainty with
    SPARK_Mode => Off  --  float arithmetic and libm functions are not proved
is

   --  The value Output (k) of each function below is the value of the plain
   --  function (same bits). Variance (k) holds the exact variances (units
   --  of the sample squared) and the covariance of its real and imaginary
   --  parts, for independent sample components. Std_Dev has one item for
   --  each sample, or one item for all samples; each item gives the real
   --  and imaginary standard uncertainty. Scratch needs
   --  N + M + Czt_Scratch_Len (N, M) items. The squared kernel uses a second
   --  transform at twice the frequency.
   --  Errors (checked in this order): Length std_dev (not 1 and not N),
   --  Invalid_Input std_dev (not finite or negative), Length variance (not
   --  M), Overflow uncertainty, Length scratch, then the rules of the plain
   --  function. Output and Variance are unchanged on an input error.

   --  Czt and its variances.
   function Czt_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome;

   --  Frft and its variances.
   function Frft_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Alpha    : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome;

   --  Dtft_Band and its variances, for complex samples.
   function Dtft_Band_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome;

   --  Dtft_Band and its variances, for real samples and real Std_Dev.
   function Dtft_Band_Real_U
     (X        : Types.Real_Array;
      Std_Dev  : Types.Real_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome;

   --  Zoom_Fft and its variances, for real samples and real Std_Dev.
   function Zoom_Fft_U
     (X            : Types.Real_Array;
      Std_Dev      : Types.Real_Array;
      Low          : Real;
      High         : Real;
      Rate         : Real;
      Include_High : Boolean;
      Output       : in out Types.Complex_Array;
      Variance     : in out Types.Variance_Array;
      Scratch      : in out Types.Complex_Array) return Outcome;

   --  The result of Amplitude_Phase_U: a value, or an error.
   type Amplitude_Phase (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Amplitude : Real;  --  in units of the value
            Phase     : Real;  --  in radians

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The uncertainty of the amplitude and of the phase of one output
   --  value, by first derivatives (a first-order estimate).
   --  Errors: Invalid_Input value (not finite); variance (not finite, not
   --  positive semidefinite); value (zero within its uncertainty).
   function Amplitude_Phase_U
     (Value : Types.Complex; Variance : Types.Variance) return Amplitude_Phase;

end Ricemath_Czt.Generic_Uncertainty;
