with Ada.Numerics;
with AUnit.Assertions;
with Czt_Fixture;
with Czt_Replay;

package body Czt_Transform_Tests is

   use AUnit.Assertions;
   use Czt_Fixture;
   use Ricemath_Czt;
   use Types;

   Values_Path : constant String := "tests/fixtures/values.tsv";

   function Number (Text : String) return Long_Float is
      Value : Long_Float;
      Ok    : Boolean;
   begin
      Parse_Float (Text, Value, Ok);
      Assert (Ok, "a number is needed: " & Text);
      return Value;
   end Number;

   --  The signal of a fixture list: pairs of re, im.
   function Signal_Of (Text : String) return Complex_Array is
      Parts  : constant Field_Vectors.Vector := Czt_Replay.List (Text);
      Count  : constant Natural := Natural (Parts.Length) / 2;
      Result : Complex_Array (0 .. Count - 1);
   begin
      for I in Result'Range loop
         Result (I) :=
           (Re => Help.From_F64 (Number (Field (Parts, 2 * I + 1))),
            Im => Help.From_F64 (Number (Field (Parts, 2 * I + 2))));
      end loop;
      return Result;
   end Signal_Of;

   function Field_Of (Items : Field_Vectors.Vector; I : Positive) return String
   is (Field (Items, I));

   Zeros_Cache : constant Complex := Zero;

   --  The replay of one function: Direct when Use_Direct, else Czt.
   procedure Replay (Use_Direct : Boolean) is
      Data   : constant Table := Read (Values_Path);
      Rows   : constant Row_Vectors.Vector := Czt_Replay.Rows (Data, "czt");
      Factor : constant Long_Float :=
        (if Use_Direct
         then Czt_Replay.Direct_Factor
         else Czt_Replay.Czt_Factor);
   begin
      Assert (Natural (Rows.Length) > 25, "enough czt rows");
      for Row of Rows loop
         declare
            Args    : constant Field_Vectors.Vector :=
              Split (Field (Row, 2), ';');
            M       : constant Natural := Natural'Value (Field_Of (Args, 3));
            X       : constant Complex_Array := Signal_Of (Field_Of (Args, 4));
            Start   : constant Real :=
              Help.From_F64 (Number (Field_Of (Args, 1)));
            Step    : constant Real :=
              Help.From_F64 (Number (Field_Of (Args, 2)));
            Output  : Complex_Array (0 .. M - 1) := [others => Zeros_Cache];
            Scratch :
              Complex_Array
                (0
                 .. Natural'Max (Fast.Czt_Scratch_Len (X'Length, M), 1) - 1) :=
                [others => Zeros_Cache];
            Done    : Outcome;
            Expect  : constant Field_Vectors.Vector :=
              Czt_Replay.List (Field (Row, 4));
            Limit   : constant Long_Float :=
              Czt_Replay.Limit
                (Factor,
                 X'Length,
                 Help.To_F64 (Help.Epsilon),
                 Number (Field (Row, 5)));
         begin
            if Use_Direct then
               Done := Direct.Czt_Direct (X, Start, Step, Output);
            else
               Done := Fast.Czt (X, Start, Step, Output, Scratch);
            end if;
            Assert (Done.Ok, "the row is valid");
            Assert (Natural (Expect.Length) = 2 * M, "expected length");
            for K in Output'Range loop
               Assert
                 (Czt_Replay.Within
                    (Help.To_F64 (Output (K).Re),
                     Number (Field (Expect, 2 * K + 1)),
                     Limit)
                  and then Czt_Replay.Within
                             (Help.To_F64 (Output (K).Im),
                              Number (Field (Expect, 2 * K + 2)),
                              Limit),
                  "a value is outside the limit");
            end loop;
         end;
      end loop;
   end Replay;

   procedure Replay_Direct is
   begin
      Replay (True);
   end Replay_Direct;

   procedure Replay_Czt is
   begin
      Replay (False);
   end Replay_Czt;

   procedure Input_Rules is
      One     : constant Complex_Array := [0 => (Re => 1.0, Im => 0.0)];
      Nan     : constant Real := Help.From_F64 (Number ("nan"));
      None    : constant Complex_Array (1 .. 0) := [others => Zero];
      Output  : Complex_Array (0 .. 1) := [others => Zero];
      Scratch : Complex_Array (0 .. 7) := [others => Zero];
      Short   : Complex_Array (0 .. 2) := [others => Zero];
      Empty   : Complex_Array (1 .. 0) := [others => Zero];
      Done    : Outcome;
   begin
      Done := Direct.Czt_Direct (None, 0.0, 0.5, Output);
      Assert
        (not Done.Ok
         and then Message (Done.Failure) = "x: length 0, expected 1",
         "direct empty");
      Done :=
        Direct.Czt_Direct ([0 => (Re => Nan, Im => 0.0)], 0.0, 0.5, Output);
      Assert
        (not Done.Ok and then Message (Done.Failure) = "x: must be finite",
         "direct nan");
      Done := Direct.Czt_Direct (One, 1.5, 0.5, Output);
      Assert
        (not Done.Ok
         and then Message (Done.Failure)
                  = "start: must be from -1 to 1 cycles for each sample",
         "direct start");
      Done := Direct.Czt_Direct (One, 0.0, Nan, Output);
      Assert
        (not Done.Ok
         and then Message (Done.Failure)
                  = "step: must be from -1 to 1 cycles for each sample",
         "direct step");
      Assert (Output = [Zero, Zero], "direct output unchanged");
      Done := Fast.Czt (None, 0.0, 0.5, Output, Scratch);
      Assert (not Done.Ok and then Done.Failure.Kind = Length, "czt empty");
      Done :=
        Fast.Czt ([0 => (Re => Nan, Im => 0.0)], 0.0, 0.5, Output, Scratch);
      Assert
        (not Done.Ok and then Done.Failure.Kind = Invalid_Input, "czt nan");
      Done := Fast.Czt (One, 2.0, 0.5, Output, Scratch);
      Assert
        (not Done.Ok and then Done.Failure.Kind = Invalid_Input, "czt start");
      Done := Fast.Czt (One, 0.0, -2.0, Output, Scratch);
      Assert
        (not Done.Ok and then Done.Failure.Kind = Invalid_Input, "czt step");
      Done := Fast.Czt (One, 0.0, 0.5, Output, Short);
      Assert
        (not Done.Ok
         and then Message (Done.Failure) = "scratch: length 3, expected 4",
         "czt short scratch");
      Assert (Output = [Zero, Zero], "czt output unchanged");
      Assert (Fast.Czt_Scratch_Len (5, 4) = 16, "scratch length");
      Assert (Fast.Czt_Scratch_Len (2, 2) = 8, "scratch length 2");
      Assert (Fast.Czt_Scratch_Len (0, 2) = 0, "scratch length of 0");
      Assert (Fast.Czt_Scratch_Len (Natural'Last, 2) = 0, "scratch overflow");
      Done := Fast.Czt (One, 0.0, 0.5, Empty, Scratch);
      Assert (Done.Ok, "an empty output is valid");
   end Input_Rules;

   type U32 is mod 2**32;

   --  The signal generator of the Rust tests.
   function Signal (N : Natural; Seed : U32) return Complex_Array is
      State  : U32 := Seed * 2_654_435_761 + 12_345;
      Result : Complex_Array (0 .. N - 1);

      function Next return Real is
      begin
         State := State * 1_664_525 + 1_013_904_223;
         return Real (Long_Float (State / 256) / 2.0**24 - 0.5);
      end Next;
   begin
      for I in Result'Range loop
         Result (I).Re := Next;
         Result (I).Im := Next;
      end loop;
      return Result;
   end Signal;

   procedure Batch_Rules is
      X       : constant Complex_Array := Signal (15, 3);
      Output  : Complex_Array (0 .. 11) := [others => Zero];
      Row     : Complex_Array (0 .. 3) := [others => Zero];
      Scratch : Complex_Array (0 .. 63) := [others => Zero];
      Done    : Outcome;
   begin
      Done := Fast.Czt_Batch (X, 5, 0.1, 0.3, Output, Scratch);
      Assert (Done.Ok, "batch is valid");
      for R in 0 .. 2 loop
         Done := Fast.Czt (X (5 * R .. 5 * R + 4), 0.1, 0.3, Row, Scratch);
         Assert (Done.Ok, "row is valid");
         Assert (Row = Output (4 * R .. 4 * R + 3), "row has the bits of czt");
      end loop;
      Done := Fast.Czt_Batch (X, 0, 0.1, 0.3, Output, Scratch);
      Assert
        (not Done.Ok and then Message (Done.Failure) = "n: must be positive",
         "n");
      Done := Fast.Czt_Batch (X (0 .. 6), 5, 0.1, 0.3, Output, Scratch);
      Assert
        (not Done.Ok
         and then Message (Done.Failure) = "x: length 7, expected 5",
         "x");
      Done := Fast.Czt_Batch (X, 5, 0.1, 0.3, Output (0 .. 4), Scratch);
      Assert
        (not Done.Ok
         and then Message (Done.Failure) = "out: length 5, expected 3",
         "out");
      Done := Fast.Czt_Batch (X, 5, 0.1, 0.3, Output, Scratch (0 .. 9));
      Assert
        (not Done.Ok
         and then Message (Done.Failure) = "scratch: length 10, expected 25",
         "scratch");
   end Batch_Rules;

   function Close (A, B : Complex; Limit : Long_Float) return Boolean
   is (abs (Help.To_F64 (A.Re - B.Re)) < Limit
       and then abs (Help.To_F64 (A.Im - B.Im)) < Limit);

   procedure Agrees_With_Direct is
      Starts : constant array (1 .. 3) of Real := [0.0, -0.3, 0.4];
      Steps  : constant array (1 .. 3) of Real := [0.015_625, 0.0123, -0.37];
      Counts : constant array (1 .. 3) of Natural := [70, 9, 33];
      Done   : Outcome;
   begin
      for N in 1 .. 70 loop
         declare
            X : constant Complex_Array := Signal (N, U32 (N));
         begin
            for Case_Index in Starts'Range loop
               declare
                  M        : constant Natural := Counts (Case_Index);
                  Fast_Out : Complex_Array (0 .. M - 1) := [others => Zero];
                  Slow     : Complex_Array (0 .. M - 1) := [others => Zero];
                  Work     :
                    Complex_Array (0 .. Fast.Czt_Scratch_Len (N, M) - 1);
               begin
                  Done :=
                    Fast.Czt
                      (X,
                       Starts (Case_Index),
                       Steps (Case_Index),
                       Fast_Out,
                       Work);
                  Assert (Done.Ok, "fast is valid");
                  Done :=
                    Direct.Czt_Direct
                      (X, Starts (Case_Index), Steps (Case_Index), Slow);
                  Assert (Done.Ok, "direct is valid");
                  for K in Slow'Range loop
                     Assert
                       (Close (Fast_Out (K), Slow (K), 1.0e-11),
                        "fast and direct differ");
                  end loop;
               end;
            end loop;
         end;
      end loop;
      declare
         X        : constant Complex_Array := Signal (4096, 7);
         Step     : constant Real := 0.0002;
         Fast_Out : Complex_Array (0 .. 4095) := [others => Zero];
         Slow     : Complex_Array (0 .. 2) := [others => Zero];
         Work     : Complex_Array (0 .. Fast.Czt_Scratch_Len (4096, 4096) - 1);
      begin
         Done := Fast.Czt (X, 0.1, Step, Fast_Out, Work);
         Assert (Done.Ok, "fast 4096 is valid");
         Done := Direct.Czt_Direct (X, 0.1 + 4093.0 * Step, Step, Slow);
         Assert (Done.Ok, "direct 4096 is valid");
         for K in Slow'Range loop
            Assert
              (Close (Fast_Out (4093 + K), Slow (K), 1.0e-9),
               "the phase is lost");
         end loop;
      end;
   end Agrees_With_Direct;

   --  The first FFT of the Rust crate: a sine and cosine for each butterfly.
   procedure Old_Fft (Data : in out Complex_Array; Forward : Boolean) is
      Len   : constant Natural := Data'Length;
      Order : Complex_Array (0 .. Len - 1) := Data;
      Bits  : Natural := 0;
      Size  : Natural := 2;
   begin
      while 2**Bits < Len loop
         Bits := Bits + 1;
      end loop;
      for I in 0 .. Len - 1 loop
         declare
            Source : Natural := I;
            Target : Natural := 0;
         begin
            for B in 1 .. Bits loop
               Target := Target * 2 + Source mod 2;
               Source := Source / 2;
            end loop;
            Order (Target) := Data (Data'First + I);
         end;
      end loop;
      Data := Order;
      while Size <= Len loop
         for Block in 0 .. Len / Size - 1 loop
            declare
               Turns : Long_Float := 0.0;
            begin
               for J in 0 .. Size / 2 - 1 loop
                  declare
                     P  : constant Natural := Data'First + Block * Size + J;
                     Q  : constant Natural := P + Size / 2;
                     SC : constant Help.Sin_Cos_Result :=
                       Help.Sin_Cos
                         (Help.From_F64 (2.0 * Ada.Numerics.Pi * Turns));
                     T  : constant Complex :=
                       Data (Q)
                       * Complex'
                           (Re => SC.Cos,
                            Im => (if Forward then -SC.Sin else SC.Sin));
                  begin
                     Data (Q) := Data (P) - T;
                     Data (P) := Data (P) + T;
                     Turns := Turns + 1.0 / Long_Float (Size);
                  end;
               end loop;
            end;
         end loop;
         Size := Size * 2;
      end loop;
   end Old_Fft;

   procedure Fft_Matches_Old_Fft is
      Lengths : constant array (1 .. 9) of Positive :=
        [2, 4, 8, 16, 32, 64, 128, 256, 1024];
   begin
      for Len of Lengths loop
         for Forward in Boolean loop
            declare
               Old : Complex_Array (0 .. Len - 1);
            begin
               for I in Old'Range loop
                  Old (I) :=
                    (Re => Help.From_F64 (Long_Float (I) * 0.125),
                     Im => Help.From_F64 (Long_Float (I) * 0.25));
               end loop;
               declare
                  Updated : Complex_Array := Old;
               begin
                  Old_Fft (Old, Forward);
                  Fast.Fft (Updated, Forward);
                  Assert (Old = Updated, "the table-free FFT differs");
               end;
            end;
         end loop;
      end loop;
   end Fft_Matches_Old_Fft;

end Czt_Transform_Tests;
