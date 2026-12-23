package body Ricemath_Czt.Generic_Band
  with SPARK_Mode => Off
is

   use Types;

   function Count (N : Natural) return Long_Float
   is (Long_Float (N));

   function Frft
     (X       : Types.Complex_Array;
      Alpha   : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome is
   begin
      if not (Alpha >= -1.0 and then Alpha <= 1.0) then
         return
           Failed
             (Invalid_Input_Error
                ("alpha", "must be finite and from -1 to 1"));
      end if;
      return Fast.Czt (X, 0.0, Alpha, Output, Scratch);
   end Frft;

   function Frft_Inverse
     (X       : Types.Complex_Array;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      --  For an empty X, Czt fails on x before it reads the step.
      Inverse : constant Real :=
        (if X'Length = 0
         then 0.0
         else Help.From_F64 (1.0 / Count (X'Length)));
      Done    : Outcome;
   begin
      if X'Length /= Output'Length then
         return Failed (Length_Error ("out", X'Length, Output'Length));
      end if;
      Done := Fast.Czt (X, 0.0, -Inverse, Output, Scratch);
      if not Done.Ok then
         return Done;
      end if;
      for V of Output loop
         V := (Re => V.Re * Inverse, Im => V.Im * Inverse);
      end loop;
      return Success;
   end Frft_Inverse;

   --  Run Czt on the first N items of Scratch (the converted input).
   function Run
     (N       : Natural;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      First : constant Natural := Scratch'First;
      Stop  : constant Natural := First + N - 1;
   begin
      return
        Fast.Czt
          (Scratch (First .. Stop),
           Start,
           Step,
           Output,
           Scratch (Stop + 1 .. Scratch'Last));
   end Run;

   --  The length rules before the conversion: Success, or the error.
   function Check_Room
     (N : Natural; M : Natural; Scratch_Length : Natural) return Outcome
   is
      Work : constant Natural := Fast.Czt_Scratch_Len (N, M);
   begin
      if Work = 0 then
         return Failed (Length_Error ("x", 1, N));
      end if;
      if Work > Natural'Last - N then
         return Failed (Overflow_Error ("dtft_band"));
      end if;
      if Scratch_Length < N + Work then
         return Failed (Length_Error ("scratch", N + Work, Scratch_Length));
      end if;
      return Success;
   end Check_Room;

   --  The rules of Czt for one zero sample: start, step, and an empty output.
   function Empty_Output
     (Start, Step : Real; Output, Scratch : in out Types.Complex_Array)
      return Outcome
   is
      One : constant Types.Complex_Array (0 .. 0) := [others => Zero];
   begin
      return Fast.Czt (One, Start, Step, Output, Scratch);
   end Empty_Output;

   function Dtft_Band
     (X       : Types.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      Room : Outcome;
   begin
      if Output'Length = 0 then
         if X'Length = 0 then
            return Failed (Length_Error ("x", 1, 0));
         end if;
         for V of X loop
            if not (Help.Is_Finite (V.Re) and then Help.Is_Finite (V.Im)) then
               return Failed (Invalid_Input_Error ("x", "must be finite"));
            end if;
         end loop;
         return Empty_Output (Start, Step, Output, Scratch);
      end if;
      Room := Check_Room (X'Length, Output'Length, Scratch'Length);
      if not Room.Ok then
         return Room;
      end if;
      for I in 0 .. X'Length - 1 loop
         Scratch (Scratch'First + I) := X (X'First + I);
      end loop;
      return Run (X'Length, Start, Step, Output, Scratch);
   end Dtft_Band;

   function Dtft_Band_Real
     (X       : Types.Real_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      Room : Outcome;
   begin
      if Output'Length = 0 then
         if X'Length = 0 then
            return Failed (Length_Error ("x", 1, 0));
         end if;
         for V of X loop
            if not Help.Is_Finite (V) then
               return Failed (Invalid_Input_Error ("x", "must be finite"));
            end if;
         end loop;
         return Empty_Output (Start, Step, Output, Scratch);
      end if;
      Room := Check_Room (X'Length, Output'Length, Scratch'Length);
      if not Room.Ok then
         return Room;
      end if;
      for I in 0 .. X'Length - 1 loop
         Scratch (Scratch'First + I) := (Re => X (X'First + I), Im => 0.0);
      end loop;
      return Run (X'Length, Start, Step, Output, Scratch);
   end Dtft_Band_Real;

end Ricemath_Czt.Generic_Band;
