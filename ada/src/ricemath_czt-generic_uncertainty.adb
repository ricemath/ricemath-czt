with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Czt.Generic_Uncertainty
  with SPARK_Mode => Off
is

   use Types;

   package Math renames Ada.Numerics.Long_Elementary_Functions;

   --  The uncertainties of one call: complex pairs, or real items.
   type Std_Source (Use_Real : Boolean) is record
      case Use_Real is
         when True =>
            Real_Items : access constant Types.Real_Array;

         when False =>
            Pair_Items : access constant Types.Complex_Array;
      end case;
   end record;

   function Std_Length (S : Std_Source) return Natural
   is (if S.Use_Real then S.Real_Items'Length else S.Pair_Items'Length);

   --  Item J (from 0) as a pair; a real item has a zero imaginary part.
   function Std_At (S : Std_Source; J : Natural) return Complex
   is (if S.Use_Real
       then (Re => S.Real_Items (S.Real_Items'First + J), Im => 0.0)
       else S.Pair_Items (S.Pair_Items'First + J));

   --  The rules on the buffers, before a value transform writes output.
   function Check
     (N        : Natural;
      Std      : Std_Source;
      M        : Natural;
      Variance : Types.Variance_Array;
      Scratch  : Types.Complex_Array) return Outcome
   is
      Count : constant Natural := Std_Length (Std);
      Work  : Natural;
      Total : Natural;
   begin
      if Count /= 1 and then Count /= N then
         return Failed (Length_Error ("std_dev", N, Count));
      end if;
      for J in 0 .. Count - 1 loop
         declare
            S : constant Complex := Std_At (Std, J);
         begin
            if not (Help.Is_Finite (S.Re) and then Help.Is_Finite (S.Im))
              or else S.Re < 0.0
              or else S.Im < 0.0
            then
               return
                 Failed
                   (Invalid_Input_Error
                      ("std_dev", "must be finite and nonnegative"));
            end if;
         end;
      end loop;
      if Variance'Length /= M then
         return Failed (Length_Error ("variance", M, Variance'Length));
      end if;
      if M = 0 or else N = 0 then
         return Success;
      end if;
      Work := Fast.Czt_Scratch_Len (N, M);
      if Work = 0 or else Work > Natural'Last - N - M then
         return Failed (Overflow_Error ("uncertainty"));
      end if;
      Total := Work + N + M;
      if Scratch'Length < Total then
         return Failed (Length_Error ("scratch", Total, Scratch'Length));
      end if;
      return Success;
   end Check;

   --  fmod (2 v, 1) as in Rust: the sign of the dividend, exact.
   function Twice (V : Real) return Real is
      Double : constant Long_Float := 2.0 * Help.To_F64 (V);
   begin
      return Help.From_F64 (Double - Long_Float'Truncation (Double));
   end Twice;

   --  Use squared kernels: sum variances and transform the component
   --  difference.
   function Propagate
     (N        : Natural;
      Std      : Std_Source;
      Start    : Real;
      Step     : Real;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome
   is
      M     : constant Natural := Variance'Length;
      F     : constant Natural := Scratch'First;
      Sum   : Real := 0.0;
      Done  : Outcome;
      Half  : constant Real := Help.From_F64 (0.5);
      Count : constant Natural := Std_Length (Std);
   begin
      if M = 0 then
         return Success;
      end if;
      for J in 0 .. N - 1 loop
         declare
            S  : constant Complex :=
              Std_At (Std, (if J < Count then J else 0));
            Re : constant Real := S.Re * S.Re;
            Im : constant Real := S.Im * S.Im;
         begin
            Sum := Sum + Re + Im;
            Scratch (F + J) := (Re => Re - Im, Im => 0.0);
         end;
      end loop;
      Done :=
        Fast.Czt
          (Scratch (F .. F + N - 1),
           Twice (Start),
           Twice (Step),
           Scratch (F + N .. F + N + M - 1),
           Scratch (F + N + M .. Scratch'Last));
      if not Done.Ok then
         return Done;
      end if;
      for K in 0 .. M - 1 loop
         declare
            C : constant Complex := Scratch (F + N + K);
            P : constant Real := (Sum + C.Re) * Half;
            Q : constant Real := (Sum - C.Re) * Half;
         begin
            Variance (Variance'First + K) :=
              (Re  => (if P < 0.0 then 0.0 else P),
               Im  => (if Q < 0.0 then 0.0 else Q),
               Cov => C.Im * Half);
         end;
      end loop;
      return Success;
   end Propagate;

   function Czt_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome
   is
      Std  : constant Std_Source :=
        (Use_Real => False, Pair_Items => Std_Dev'Unrestricted_Access);
      Done : Outcome :=
        Check (X'Length, Std, Output'Length, Variance, Scratch);
   begin
      if Done.Ok then
         Done := Fast.Czt (X, Start, Step, Output, Scratch);
      end if;
      if Done.Ok then
         Done := Propagate (X'Length, Std, Start, Step, Variance, Scratch);
      end if;
      return Done;
   end Czt_U;

   function Frft_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Alpha    : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome
   is
      Std  : constant Std_Source :=
        (Use_Real => False, Pair_Items => Std_Dev'Unrestricted_Access);
      Done : Outcome :=
        Check (X'Length, Std, Output'Length, Variance, Scratch);
   begin
      if Done.Ok then
         Done := Band.Frft (X, Alpha, Output, Scratch);
      end if;
      if Done.Ok then
         Done := Propagate (X'Length, Std, 0.0, Alpha, Variance, Scratch);
      end if;
      return Done;
   end Frft_U;

   function Dtft_Band_U
     (X        : Types.Complex_Array;
      Std_Dev  : Types.Complex_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome
   is
      Std  : constant Std_Source :=
        (Use_Real => False, Pair_Items => Std_Dev'Unrestricted_Access);
      Done : Outcome :=
        Check (X'Length, Std, Output'Length, Variance, Scratch);
   begin
      if Done.Ok then
         Done := Band.Dtft_Band (X, Start, Step, Output, Scratch);
      end if;
      if Done.Ok then
         Done := Propagate (X'Length, Std, Start, Step, Variance, Scratch);
      end if;
      return Done;
   end Dtft_Band_U;

   function Dtft_Band_Real_U
     (X        : Types.Real_Array;
      Std_Dev  : Types.Real_Array;
      Start    : Real;
      Step     : Real;
      Output   : in out Types.Complex_Array;
      Variance : in out Types.Variance_Array;
      Scratch  : in out Types.Complex_Array) return Outcome
   is
      Std  : constant Std_Source :=
        (Use_Real => True, Real_Items => Std_Dev'Unrestricted_Access);
      Done : Outcome :=
        Check (X'Length, Std, Output'Length, Variance, Scratch);
   begin
      if Done.Ok then
         Done := Band.Dtft_Band_Real (X, Start, Step, Output, Scratch);
      end if;
      if Done.Ok then
         Done := Propagate (X'Length, Std, Start, Step, Variance, Scratch);
      end if;
      return Done;
   end Dtft_Band_Real_U;

   function Zoom_Fft_U
     (X            : Types.Real_Array;
      Std_Dev      : Types.Real_Array;
      Low          : Real;
      High         : Real;
      Rate         : Real;
      Include_High : Boolean;
      Output       : in out Types.Complex_Array;
      Variance     : in out Types.Variance_Array;
      Scratch      : in out Types.Complex_Array) return Outcome
   is
      Std   : constant Std_Source :=
        (Use_Real => True, Real_Items => Std_Dev'Unrestricted_Access);
      Done  : Outcome :=
        Check (X'Length, Std, Output'Length, Variance, Scratch);
      Start : Real;
      Step  : Real;
   begin
      if Done.Ok then
         Done :=
           Zoom.Zoom_Fft (X, Low, High, Rate, Include_High, Output, Scratch);
      end if;
      if not Done.Ok then
         return Done;
      end if;
      Start := Help.From_F64 (Help.To_F64 (Low) / Help.To_F64 (Rate));
      Step :=
        Help.From_F64
          (((Help.To_F64 (High) - Help.To_F64 (Low)) / Help.To_F64 (Rate))
           / Band.Count
               (Natural'Max
                  ((if Include_High
                    then (if Output'Length > 0 then Output'Length - 1 else 0)
                    else Output'Length),
                   1)));
      return Propagate (X'Length, Std, Start, Step, Variance, Scratch);
   end Zoom_Fft_U;

   function Hypot (A, B : Long_Float) return Long_Float is
      Big : constant Long_Float := Long_Float'Max (abs A, abs B);
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      return Big * Math.Sqrt ((A / Big)**2 + (B / Big)**2);
   end Hypot;

   function Amplitude_Phase_U
     (Value : Types.Complex; Variance : Types.Variance) return Amplitude_Phase
   is
      Re  : constant Long_Float := Help.To_F64 (Value.Re);
      Im  : constant Long_Float := Help.To_F64 (Value.Im);
      Vr  : constant Long_Float := Help.To_F64 (Variance.Re);
      Vi  : constant Long_Float := Help.To_F64 (Variance.Im);
      Cov : constant Long_Float := Help.To_F64 (Variance.Cov);
      Fin : constant Boolean :=
        Help.Is_Finite (Value.Re) and then Help.Is_Finite (Value.Im);
   begin
      if not Fin then
         return
           (Ok      => False,
            Failure => Invalid_Input_Error ("value", "must be finite"));
      end if;
      if not (Help.Is_Finite (Variance.Re)
              and then Help.Is_Finite (Variance.Im)
              and then Help.Is_Finite (Variance.Cov))
        or else Vr < 0.0
        or else Vi < 0.0
        or else abs Cov > Math.Sqrt (Vr) * Math.Sqrt (Vi)
      then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error
                ("variance", "must be finite and positive semidefinite"));
      end if;
      declare
         Radius : constant Long_Float := Hypot (Re, Im);
      begin
         if Radius <= Math.Sqrt (Vr + Vi) then
            return
              (Ok      => False,
               Failure =>
                 Invalid_Input_Error
                   ("value", "is zero within its uncertainty"));
         end if;
         declare
            A         : constant Long_Float := Re / Radius;
            B         : constant Long_Float := Im / Radius;
            Amplitude : constant Long_Float :=
              Long_Float'Max
                (A * A * Vr + B * B * Vi + 2.0 * A * B * Cov, 0.0);
            Phase     : constant Long_Float :=
              Long_Float'Max
                (B * B * Vr + A * A * Vi - 2.0 * A * B * Cov, 0.0);
         begin
            return
              (Ok        => True,
               Amplitude => Help.From_F64 (Math.Sqrt (Amplitude)),
               Phase     => Help.From_F64 (Math.Sqrt (Phase) / Radius));
         end;
      end;
   end Amplitude_Phase_U;

end Ricemath_Czt.Generic_Uncertainty;
