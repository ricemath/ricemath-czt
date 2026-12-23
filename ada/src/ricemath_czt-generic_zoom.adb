package body Ricemath_Czt.Generic_Zoom
  with SPARK_Mode => Off
is

   use Types;

   --  Check the endpoints before writing any output.
   function Check_Band (Low, High : Real) return Outcome is
   begin
      if not Help.Is_Finite (Low) or else Low < 0.0 then
         return
           Failed
             (Invalid_Input_Error ("low", "must be finite and nonnegative"));
      end if;
      if not Help.Is_Finite (High) or else High <= Low then
         return
           Failed
             (Invalid_Input_Error
                ("high", "must be finite and greater than low"));
      end if;
      return Success;
   end Check_Band;

   function Intervals (M : Natural; Include_High : Boolean) return Long_Float
   is
      Base : constant Natural :=
        (if Include_High then (if M > 0 then M - 1 else 0) else M);
   begin
      return Long_Float (Natural'Max (Base, 1));
   end Intervals;

   function Band_Frequencies
     (Low          : Real;
      High         : Real;
      Include_High : Boolean;
      Output       : in out Types.Real_Array) return Outcome
   is
      Checked : constant Outcome := Check_Band (Low, High);
      M       : constant Natural := Output'Length;
      Divisor : constant Long_Float := Intervals (M, Include_High);
      Low64   : constant Long_Float := Help.To_F64 (Low);
      High64  : constant Long_Float := Help.To_F64 (High);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      for K in 0 .. M - 1 loop
         if Include_High and then M > 1 and then K = M - 1 then
            Output (Output'First + K) := High;
         else
            Output (Output'First + K) :=
              Help.From_F64
                (Low64 + (High64 - Low64) * (Long_Float (K) / Divisor));
         end if;
      end loop;
      return Success;
   end Band_Frequencies;

   --  The rules on the endpoints, the rate and the signal.
   function Check_All
     (X : Types.Real_Array; Low, High, Rate : Real) return Outcome
   is
      Band : constant Outcome := Check_Band (Low, High);
   begin
      if not Band.Ok then
         return Band;
      end if;
      if not Help.Is_Finite (Rate) or else Rate <= 0.0 then
         return
           Failed
             (Invalid_Input_Error ("rate", "must be finite and positive"));
      end if;
      if High > Rate then
         return
           Failed (Invalid_Input_Error ("high", "must not exceed rate"));
      end if;
      if X'Length = 0 then
         return Failed (Length_Error ("x", 1, 0));
      end if;
      for V of X loop
         if not Help.Is_Finite (V) then
            return Failed (Invalid_Input_Error ("x", "must be finite"));
         end if;
      end loop;
      return Success;
   end Check_All;

   function Zoom_Fft
     (X            : Types.Real_Array;
      Low          : Real;
      High         : Real;
      Rate         : Real;
      Include_High : Boolean;
      Output       : in out Types.Complex_Array;
      Scratch      : in out Types.Complex_Array) return Outcome
   is
      Checked : constant Outcome := Check_All (X, Low, High, Rate);
      Work    : Natural;
      First   : constant Natural := Scratch'First;
      Start   : Real;
      Step    : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Output'Length = 0 then
         return Success;
      end if;
      Work := Fast.Czt_Scratch_Len (X'Length, Output'Length);
      if Work = 0 or else Work > Natural'Last - X'Length then
         return Failed (Overflow_Error ("zoom_fft"));
      end if;
      if Scratch'Length < X'Length + Work then
         return
           Failed
             (Length_Error ("scratch", X'Length + Work, Scratch'Length));
      end if;
      for I in 0 .. X'Length - 1 loop
         Scratch (First + I) := (Re => X (X'First + I), Im => 0.0);
      end loop;
      Start := Help.From_F64 (Help.To_F64 (Low) / Help.To_F64 (Rate));
      Step :=
        Help.From_F64
          (((Help.To_F64 (High) - Help.To_F64 (Low)) / Help.To_F64 (Rate))
           / Intervals (Output'Length, Include_High));
      return
        Fast.Czt
          (Scratch (First .. First + X'Length - 1),
           Start,
           Step,
           Output,
           Scratch (First + X'Length .. Scratch'Last));
   end Zoom_Fft;

end Ricemath_Czt.Generic_Zoom;
