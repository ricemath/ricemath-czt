with Ada.Numerics;

package body Ricemath_Czt.Generic_Direct
  with SPARK_Mode => Off
is

   use Types;

   --  e^(-2 pi i turns), with the whole turns removed first.
   function Unit (Turns : Real) return Complex is
      Angle : constant Real :=
        Help.From_F64 (2.0 * Ada.Numerics.Pi) * (Turns - Help.Round (Turns));
      SC    : constant Help.Sin_Cos_Result := Help.Sin_Cos (Angle);
   begin
      return (Re => SC.Cos, Im => -SC.Sin);
   end Unit;

   --  The input rules of Czt_Direct, in the order of the Rust function.
   function Check_Input
     (X : Types.Complex_Array; Start, Step : Real) return Outcome is
   begin
      if X'Length = 0 then
         return Failed (Length_Error ("x", 1, 0));
      end if;
      for V of X loop
         if not (Help.Is_Finite (V.Re) and then Help.Is_Finite (V.Im)) then
            return Failed (Invalid_Input_Error ("x", "must be finite"));
         end if;
      end loop;
      if not (Start >= -1.0 and then Start <= 1.0) then
         return
           Failed
             (Invalid_Input_Error
                ("start", "must be from -1 to 1 cycles for each sample"));
      end if;
      if not (Step >= -1.0 and then Step <= 1.0) then
         return
           Failed
             (Invalid_Input_Error
                ("step", "must be from -1 to 1 cycles for each sample"));
      end if;
      return Success;
   end Check_Input;

   function Czt_Direct
     (X      : Types.Complex_Array;
      Start  : Real;
      Step   : Real;
      Output : in out Types.Complex_Array) return Outcome
   is
      Checked   : constant Outcome := Check_Input (X, Start, Step);
      K         : Real := 0.0;
      N         : Real;
      Frequency : Real;
      Sum       : Complex;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      for Slot in Output'Range loop
         Frequency := Start + K * Step;
         Sum := Zero;
         N := 0.0;
         for Value of X loop
            Sum := Sum + Value * Unit (N * Frequency);
            N := N + 1.0;
         end loop;
         Output (Slot) := Sum;
         K := K + 1.0;
      end loop;
      return Success;
   end Czt_Direct;

end Ricemath_Czt.Generic_Direct;
