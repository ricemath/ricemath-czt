package body Ricemath_Czt.Generic_Spiral
  with SPARK_Mode => Off
is

   use Types;

   function Finite (V : Complex) return Boolean
   is (Help.Is_Finite (V.Re) and then Help.Is_Finite (V.Im));

   --  The inverse of a nonzero finite number, without squaring its
   --  unscaled components.
   function Inverse (V : Complex) return Complex is
      Real_Abs : constant Real := abs V.Re;
      Imag_Abs : constant Real := abs V.Im;
      Scale    : constant Real :=
        (if Real_Abs > Imag_Abs then Real_Abs else Imag_Abs);
      Re       : constant Real := V.Re / Scale;
      Im       : constant Real := V.Im / Scale;
      Norm     : constant Real := Re * Re + Im * Im;
   begin
      return (Re => (Re / Norm) / Scale, Im => ((-Im) / Norm) / Scale);
   end Inverse;

   --  The input rules, in the order of the Rust function.
   function Check
     (X : Types.Complex_Array; A, W : Complex) return Outcome is
   begin
      if X'Length = 0 then
         return Failed (Length_Error ("x", 1, 0));
      end if;
      for V of X loop
         if not Finite (V) then
            return Failed (Invalid_Input_Error ("x", "must be finite"));
         end if;
      end loop;
      if not Finite (A) or else (A.Re = 0.0 and then A.Im = 0.0) then
         return
           Failed (Invalid_Input_Error ("a", "must be finite and nonzero"));
      end if;
      if not Finite (W) or else (W.Re = 0.0 and then W.Im = 0.0) then
         return
           Failed (Invalid_Input_Error ("w", "must be finite and nonzero"));
      end if;
      return Success;
   end Check;

   function Czt_Spiral
     (X       : Types.Complex_Array;
      A       : Types.Complex;
      W       : Types.Complex;
      Output  : in out Types.Complex_Array;
      Scratch : in out Types.Complex_Array) return Outcome
   is
      Checked : constant Outcome := Check (X, A, W);
      One     : constant Complex := (Re => 1.0, Im => 0.0);
      Point   : Complex := One;
      Power   : Complex;
      Sum     : Complex;
      Term    : Complex;
      Slot    : Natural;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Output'Length = 0 then
         return Success;
      end if;
      if Scratch'Length < Output'Length then
         return
           Failed (Length_Error ("scratch", Output'Length, Scratch'Length));
      end if;
      if X'Length > 1 then
         Point := Inverse (A);
         if not Finite (Point) then
            return Failed (Overflow_Error ("czt_spiral"));
         end if;
      end if;
      for K in 0 .. Output'Length - 1 loop
         if K > 0 and then X'Length > 1 then
            Point := Point * W;
            if not Finite (Point) then
               return Failed (Overflow_Error ("czt_spiral"));
            end if;
         end if;
         Power := One;
         Sum := Zero;
         for N in 0 .. X'Length - 1 loop
            if N > 0 then
               Power := Power * Point;
               if not Finite (Power) then
                  return Failed (Overflow_Error ("czt_spiral"));
               end if;
            end if;
            Term := X (X'First + N) * Power;
            if not Finite (Term) then
               return Failed (Overflow_Error ("czt_spiral"));
            end if;
            Sum := Sum + Term;
            if not Finite (Sum) then
               return Failed (Overflow_Error ("czt_spiral"));
            end if;
         end loop;
         Slot := Scratch'First + K;
         Scratch (Slot) := Sum;
      end loop;
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) := Scratch (Scratch'First + K);
      end loop;
      return Success;
   end Czt_Spiral;

end Ricemath_Czt.Generic_Spiral;
