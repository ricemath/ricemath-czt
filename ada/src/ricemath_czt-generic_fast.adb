with Ada.Numerics;

package body Ricemath_Czt.Generic_Fast
  with SPARK_Mode => Off
is

   use Types;

   --  Phases are whole numbers of 2^-96, counted modulo 2^97 (that is,
   --  modulo 2 in units of pi). U128 wraps like the Rust u128.
   type U128 is mod 2**128;

   Mask : constant U128 := 2**97 - 1;

   Pi_64  : constant Long_Float := Ada.Numerics.Pi;
   Tau_64 : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   function Pow2 (Exponent : Natural) return U128
   is (U128'(2)**Exponent);

   --  T as a fixed-point number in units of 2^-96, in two's complement.
   --  |T| is at most 2.
   function Fixed (T : Long_Float) return U128 is
      Size      : constant Long_Float := abs T;
      Exponent  : constant Integer :=
        (if Size = 0.0 then 0 else Long_Float'Exponent (Size)) - 53;
      Mantissa  : constant U128 :=
        U128 (Long_Float'Truncation (Long_Float'Fraction (Size) * 2.0**53));
      Shift     : constant Integer := Exponent + 96;
      Magnitude : U128;
   begin
      if Shift >= 0 then
         Magnitude := Mantissa * Pow2 (Integer'Min (Shift, 127));
      elsif -Shift >= 128 then
         Magnitude := 0;
      else
         Magnitude := Mantissa / Pow2 (-Shift);
      end if;
      if T < 0.0 then
         return (0 - Magnitude) and Mask;
      end if;
      return Magnitude and Mask;
   end Fixed;

   --  e^(i pi p / 2^96), for a phase p modulo 2^97.
   function Cis (Phase : U128) return Complex is
      P     : constant U128 := Phase and Mask;
      Scale : constant Long_Float := 1.0 / 4_294_967_296.0;

      function Limb (Shift : Natural) return Long_Float
      is (Long_Float ((P / Pow2 (Shift)) and 16#FFFF_FFFF#));

      --  The phase in units of pi, in 0 .. 2.
      Turns : Long_Float :=
        (Limb (64)
         + Long_Float (P / Pow2 (96)) * 4_294_967_296.0
         + (Limb (32) + Limb (0) * Scale) * Scale)
        * Scale;
   begin
      if Turns >= 1.0 then
         Turns := Turns - 2.0;
      end if;
      declare
         SC : constant Help.Sin_Cos_Result :=
           Help.Sin_Cos (Help.From_F64 (Pi_64 * Turns));
      begin
         return (Re => SC.Cos, Im => SC.Sin);
      end;
   end Cis;

   --  The phase Count * T in the units of Cis, with no loss of digits.
   function Product (Count : Natural; T : U128) return U128
   is ((U128 (Count) * T) and Mask);

   --  The phase K^2 T for the chirp: the square is exact, and the product
   --  is exact modulo 2.
   function Square (K : Natural; T : U128) return U128
   is ((U128 (K) * U128 (K) * T) and Mask);

   function Czt_Scratch_Len (N, M : Natural) return Natural is
      Need  : constant Long_Long_Integer :=
        Long_Long_Integer (N) + Long_Long_Integer (M) - 1;
      Power : Long_Long_Integer := 1;
   begin
      if N = 0 or else M = 0 then
         return 0;
      end if;
      while Power < Need loop
         Power := Power * 2;
      end loop;
      if Power * 2 > Long_Long_Integer (Natural'Last) then
         return 0;
      end if;
      return Natural (Power * 2);
   end Czt_Scratch_Len;

   --  The input rules that Czt and Czt_Direct share, in the Rust order.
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

   procedure Fft (Data : in out Types.Complex_Array; Forward : Boolean) is
      Len    : constant Natural := Data'Length;
      First  : constant Natural := Data'First;
      Bits   : Natural := 0;
      Size   : Natural := 2;
      Half   : Natural;
      Turns  : Long_Float;
      Step   : Long_Float;
      Twin   : Complex;
      Swap   : Complex;
      P, Q   : Natural;
      Source : Natural;
      Target : Natural;
   begin
      while 2**Bits < Len loop
         Bits := Bits + 1;
      end loop;
      if Len < 2 or else 2**Bits /= Len then
         return;
      end if;
      for I in 0 .. Len - 1 loop
         Source := I;
         Target := 0;
         for B in 1 .. Bits loop
            Target := Target * 2 + Source mod 2;
            Source := Source / 2;
         end loop;
         if I < Target then
            Swap := Data (First + I);
            Data (First + I) := Data (First + Target);
            Data (First + Target) := Swap;
         end if;
      end loop;
      while Size <= Len loop
         Half := Size / 2;
         Step := 1.0 / Long_Float (Size);
         Turns := 0.0;
         for Offset in 0 .. Half - 1 loop
            declare
               SC : constant Help.Sin_Cos_Result :=
                 Help.Sin_Cos (Help.From_F64 (Tau_64 * Turns));
            begin
               Twin :=
                 (Re => SC.Cos, Im => (if Forward then -SC.Sin else SC.Sin));
            end;
            Turns := Turns + Step;
            for Block in 0 .. Len / Size - 1 loop
               P := First + Block * Size + Offset;
               Q := P + Half;
               Swap := Data (Q) * Twin;
               Data (Q) := Data (P) - Swap;
               Data (P) := Data (P) + Swap;
            end loop;
         end loop;
         Size := Size * 2;
      end loop;
   end Fft;

   --  The factor 2^-k for a length 2^k: the Rust loop of halvings.
   function Inverse_Of (Len : Natural) return Real is
      Result : Real := 1.0;
      Rest   : Natural := Len;
   begin
      while Rest > 1 loop
         Result := Result * Help.From_F64 (0.5);
         Rest := Rest / 2;
      end loop;
      return Result;
   end Inverse_Of;

   --  Fill the kernel B (B0 .. B0 + Len - 1) of the chirp, as Rust does.
   procedure Fill_Kernel
     (Scratch : in out Types.Complex_Array;
      First   : Natural;
      Len     : Natural;
      N, M    : Natural;
      T       : U128) is
   begin
      Scratch (First .. First + Len - 1) := [others => Zero];
      for J in 0 .. M - 1 loop
         Scratch (First + J) := Cis (Square (J, T));
      end loop;
      for I in 0 .. N - 2 loop
         Scratch (First + Len - 1 - I) := Cis (Square (I + 1, T));
      end loop;
   end Fill_Kernel;

   function Czt
     (X       : Types.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      Checked : constant Outcome := Check_Input (X, Start, Step);
      M       : constant Natural := Output'Length;
      Total   : Natural;
      Len     : Natural;
      A0      : constant Natural := Scratch'First;
      B0      : Natural;
      S, T    : U128;
      Inverse : Real;
      Value   : Complex;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if M = 0 then
         return Success;
      end if;
      Total := Czt_Scratch_Len (X'Length, M);
      if Total = 0 then
         return Failed (Overflow_Error ("czt"));
      end if;
      if Scratch'Length < Total then
         return Failed (Length_Error ("scratch", Total, Scratch'Length));
      end if;
      Len := Total / 2;
      B0 := A0 + Len;
      S := Fixed (Help.To_F64 (Start));
      T := Fixed (Help.To_F64 (Step));
      Scratch (A0 .. A0 + Len - 1) := [others => Zero];
      for N in 0 .. X'Length - 1 loop
         Scratch (A0 + N) :=
           X (X'First + N) * Cis (0 - (Product (N, S * 2) + Square (N, T)));
      end loop;
      Fill_Kernel (Scratch, B0, Len, X'Length, M, T);
      Fft (Scratch (A0 .. A0 + Len - 1), True);
      Fft (Scratch (B0 .. B0 + Len - 1), True);
      for I in 0 .. Len - 1 loop
         Scratch (A0 + I) := Scratch (A0 + I) * Scratch (B0 + I);
      end loop;
      Fft (Scratch (A0 .. A0 + Len - 1), False);
      Inverse := Inverse_Of (Len);
      for K in 0 .. M - 1 loop
         Value := Scratch (A0 + K) * Cis (0 - Square (K, T));
         Output (Output'First + K) :=
           (Re => Value.Re * Inverse, Im => Value.Im * Inverse);
      end loop;
      return Success;
   end Czt;

   --  Validate the flat row layout without division by zero.
   procedure Batch_Shape
     (Length, N, Output : Natural;
      Rows, M           : out Natural;
      Failure           : out Outcome) is
   begin
      Rows := 0;
      M := 0;
      Failure := Success;
      if N = 0 then
         Failure := Failed (Invalid_Input_Error ("n", "must be positive"));
      elsif Length = 0 or else Length mod N /= 0 then
         Failure := Failed (Length_Error ("x", N, Length));
      else
         Rows := Length / N;
         if Output mod Rows /= 0 then
            Failure := Failed (Length_Error ("out", Rows, Output));
         else
            M := Output / Rows;
         end if;
      end if;
   end Batch_Shape;

   function Czt_Batch
     (X       : Types.Complex_Array;
      N       : Natural;
      Start   : Real;
      Step    : Real;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      Rows, M  : Natural;
      Shaped   : Outcome;
      Work     : Natural;
      Total    : Long_Long_Integer;
      Len      : Natural;
      S0       : constant Natural := Scratch'First;
      Out_Base : Natural;
      A0, B0   : Natural;
      S, T     : U128;
      Inverse  : Real;
      Value    : Complex;
      Checked  : Outcome;
   begin
      Batch_Shape (X'Length, N, Output'Length, Rows, M, Shaped);
      if not Shaped.Ok then
         return Shaped;
      end if;
      Checked := Check_Input (X, Start, Step);
      if not Checked.Ok then
         return Checked;
      end if;
      if Output'Length = 0 then
         return Success;
      end if;
      Work := Czt_Scratch_Len (N, M);
      Total :=
        Long_Long_Integer (Work)
        + Long_Long_Integer (N)
        + Long_Long_Integer (M);
      if Work = 0 or else Total > Long_Long_Integer (Natural'Last) then
         return Failed (Overflow_Error ("czt_batch"));
      end if;
      if Long_Long_Integer (Scratch'Length) < Total then
         return
           Failed (Length_Error ("scratch", Natural (Total), Scratch'Length));
      end if;
      Len := Work / 2;
      Out_Base := S0 + N;
      A0 := Out_Base + M;
      B0 := A0 + Len;
      S := Fixed (Help.To_F64 (Start));
      T := Fixed (Help.To_F64 (Step));
      for J in 0 .. N - 1 loop
         Scratch (S0 + J) := Cis (0 - (Product (J, S * 2) + Square (J, T)));
      end loop;
      for K in 0 .. M - 1 loop
         Scratch (Out_Base + K) := Cis (0 - Square (K, T));
      end loop;
      Fill_Kernel (Scratch, B0, Len, N, M, T);
      Fft (Scratch (B0 .. B0 + Len - 1), True);
      Inverse := Inverse_Of (Len);
      for Row in 0 .. Rows - 1 loop
         Scratch (A0 .. A0 + Len - 1) := [others => Zero];
         for J in 0 .. N - 1 loop
            Scratch (A0 + J) := X (X'First + Row * N + J) * Scratch (S0 + J);
         end loop;
         Fft (Scratch (A0 .. A0 + Len - 1), True);
         for I in 0 .. Len - 1 loop
            Scratch (A0 + I) := Scratch (A0 + I) * Scratch (B0 + I);
         end loop;
         Fft (Scratch (A0 .. A0 + Len - 1), False);
         for K in 0 .. M - 1 loop
            Value := Scratch (A0 + K) * Scratch (Out_Base + K);
            Value := (Re => Value.Re * Inverse, Im => Value.Im * Inverse);
            if not (Help.Is_Finite (Value.Re)
                    and then Help.Is_Finite (Value.Im))
            then
               return Failed (Overflow_Error ("czt_batch"));
            end if;
            Output (Output'First + Row * M + K) := Value;
         end loop;
      end loop;
      return Success;
   end Czt_Batch;

end Ricemath_Czt.Generic_Fast;
