with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Czt_Fixture;
with Czt_Replay;

package body Czt_Transform_Tests is

   use AUnit.Assertions;
   use Czt_Fixture;
   use Ricemath_Czt;
   use Types;

   --  The reference sums are in Long_Float for both types: a sum in Float
   --  loses more digits in its phase than the function under test.
   package Wide_Types is new Ricemath_Czt.Generic_Types (Long_Float);
   package Wide_Help is new Ricemath_Czt.Generic_Float (Long_Float);
   package Wide_Direct is new
     Ricemath_Czt.Generic_Direct (Long_Float, Wide_Types, Wide_Help);
   Values_Path : constant String := "tests/fixtures/values.tsv";
   Fresh_Path  : constant String := "tests/sverif/generated/fresh_points.tsv";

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

   --  True when Got is within Limit of the Long_Float sum of X at Frequency.
   function Close_To_Sum
     (Got       : Complex;
      X         : Complex_Array;
      Frequency : Long_Float;
      K         : Natural;
      Limit     : Long_Float) return Boolean
   is
      Wide : Wide_Types.Complex_Array (X'Range);
      Sum  : Wide_Types.Complex_Array (0 .. K) := [others => Wide_Types.Zero];
   begin
      for I in X'Range loop
         Wide (I) :=
           (Re => Help.To_F64 (X (I).Re), Im => Help.To_F64 (X (I).Im));
      end loop;
      Assert (Wide_Direct.Czt_Direct (Wide, 0.0, Frequency, Sum).Ok, "sum");
      return
        abs (Help.To_F64 (Got.Re) - Sum (K).Re) < Limit
        and then abs (Help.To_F64 (Got.Im) - Sum (K).Im) < Limit;
   end Close_To_Sum;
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

   --  The real samples of a fixture list: the first number of each pair.
   function Reals_Of (Text : String) return Real_Array is
      Parts  : constant Field_Vectors.Vector := Czt_Replay.List (Text);
      Result : Real_Array (0 .. Natural (Parts.Length) / 2 - 1);
   begin
      for I in Result'Range loop
         Result (I) := Help.From_F64 (Number (Field (Parts, 2 * I + 1)));
      end loop;
      return Result;
   end Reals_Of;

   --  True when the outcome is an input or length error for Name.
   function Named (O : Outcome; Name : String) return Boolean
   is (not O.Ok
       and then (case O.Failure.Kind is
                   when Invalid_Input => Image (O.Failure.Input_Name) = Name,
                   when Length        => Image (O.Failure.Length_Name) = Name,
                   when others        => False));

   function Eps64 return Long_Float
   is (Help.To_F64 (Help.Epsilon));

   --  A tolerance for the checks that Rust makes in f64 only.
   function Loose (Long_Bound : Long_Float) return Long_Float
   is (if Real'Digits > 10 then Long_Bound else Long_Bound * 1.0E+6);

   type Nat_List is array (Positive range <>) of Natural;

   Sentinel : constant Complex := (Re => 7.0, Im => -2.0);
   One      : constant Complex := (Re => 1.0, Im => 0.0);

   function Nan return Real
   is (Help.From_F64 (Number ("nan")));

   function Inf return Real
   is (Help.From_F64 (Number ("inf")));

   function Near (A, B : Real; Bound : Long_Float) return Boolean
   is (Czt_Replay.Within (Help.To_F64 (A), Help.To_F64 (B), Bound));

   function Sin64 (X : Long_Float) return Real
   is (Help.From_F64 (Ada.Numerics.Long_Elementary_Functions.Sin (X)));

   function Cos64 (X : Long_Float) return Real
   is (Help.From_F64 (Ada.Numerics.Long_Elementary_Functions.Cos (X)));

   --  Each value of Output is within Limit of the list of expected numbers.
   procedure Check_Values
     (Output : Complex_Array;
      Expect : Field_Vectors.Vector;
      Limit  : Long_Float) is
   begin
      Assert (Natural (Expect.Length) = 2 * Output'Length, "expected length");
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
   end Check_Values;

   procedure Replay_Spiral is
      Data : constant Table := Read (Values_Path);
      Rows : constant Row_Vectors.Vector :=
        Czt_Replay.Rows (Data, "czt_spiral");
   begin
      Assert (Natural (Rows.Length) = 18, "spiral rows");
      for Row of Rows loop
         declare
            Args    : constant Field_Vectors.Vector :=
              Split (Field (Row, 2), ';');
            M       : constant Natural := Natural'Value (Field_Of (Args, 5));
            X       : constant Complex_Array := Signal_Of (Field_Of (Args, 6));
            A       : constant Complex :=
              (Re => Help.From_F64 (Number (Field_Of (Args, 1))),
               Im => Help.From_F64 (Number (Field_Of (Args, 2))));
            W       : constant Complex :=
              (Re => Help.From_F64 (Number (Field_Of (Args, 3))),
               Im => Help.From_F64 (Number (Field_Of (Args, 4))));
            Output  : Complex_Array (0 .. M - 1) := [others => Zero];
            Scratch : Complex_Array (0 .. M - 1) := [others => Zero];
            Limit   : constant Long_Float :=
              16.0
              * Long_Float (X'Length * (M + 1))
              * Eps64
              * Number (Field (Row, 5));
         begin
            Assert
              (Spiral.Czt_Spiral (X, A, W, Output, Scratch).Ok,
               "the spiral row is valid");
            Check_Values (Output, Czt_Replay.List (Field (Row, 4)), Limit);
         end;
      end loop;
   end Replay_Spiral;

   procedure Replay_Zoom is
      Data  : constant Table := Read (Values_Path);
      Zooms : constant Row_Vectors.Vector :=
        Czt_Replay.Rows (Data, "zoom_fft");
      Bands : constant Row_Vectors.Vector :=
        Czt_Replay.Rows (Data, "band_frequencies");
   begin
      Assert (Natural (Zooms.Length) = 24, "zoom rows");
      Assert (Natural (Bands.Length) = 24, "band rows");
      for Row of Zooms loop
         declare
            Args    : constant Field_Vectors.Vector :=
              Split (Field (Row, 2), ';');
            M       : constant Natural := Natural'Value (Field_Of (Args, 4));
            X       : constant Real_Array := Reals_Of (Field_Of (Args, 6));
            Output  : Complex_Array (0 .. M - 1) := [others => Zero];
            Scratch :
              Complex_Array
                (0 .. X'Length + Fast.Czt_Scratch_Len (X'Length, M) - 1) :=
                [others => Zero];
            Limit   : constant Long_Float :=
              Czt_Replay.Limit
                (32.0, X'Length, Eps64, Number (Field (Row, 5)));
         begin
            Assert
              (Zoom.Zoom_Fft
                 (X,
                  Help.From_F64 (Number (Field_Of (Args, 1))),
                  Help.From_F64 (Number (Field_Of (Args, 2))),
                  Help.From_F64 (Number (Field_Of (Args, 3))),
                  Field_Of (Args, 5) = "1",
                  Output,
                  Scratch)
                 .Ok,
               "the zoom row is valid");
            Check_Values (Output, Czt_Replay.List (Field (Row, 4)), Limit);
         end;
      end loop;
      for Row of Bands loop
         declare
            Args   : constant Field_Vectors.Vector :=
              Split (Field (Row, 2), ';');
            M      : constant Natural := Natural'Value (Field_Of (Args, 3));
            High   : constant Long_Float := Number (Field_Of (Args, 2));
            Output : Real_Array (0 .. M - 1) := [others => 0.0];
            Expect : constant Field_Vectors.Vector :=
              Czt_Replay.List (Field (Row, 4));
         begin
            Assert
              (Zoom.Band_Frequencies
                 (Help.From_F64 (Number (Field_Of (Args, 1))),
                  Help.From_F64 (High),
                  Field_Of (Args, 4) = "1",
                  Output)
                 .Ok,
               "the band row is valid");
            Assert (Natural (Expect.Length) = M, "band length");
            for K in Output'Range loop
               Assert
                 (Czt_Replay.Within
                    (Help.To_F64 (Output (K)),
                     Number (Field (Expect, K + 1)),
                     4.0 * Eps64 * High),
                  "a frequency is outside the limit");
            end loop;
         end;
      end loop;
   end Replay_Zoom;

   function Unit (Cycles : Long_Float) return Complex is
      SC : constant Help.Sin_Cos_Result :=
        Help.Sin_Cos (Help.From_F64 (2.0 * Ada.Numerics.Pi * Cycles));
   begin
      return (Re => SC.Cos, Im => SC.Sin);
   end Unit;

   --  Rust circle: a unit circle spiral agrees with Czt.
   procedure Spiral_Circle is
      Starts : constant array (1 .. 3) of Long_Float := [0.0, -0.3, 0.4];
      Steps  : constant array (1 .. 3) of Long_Float := [0.0, 0.0123, -0.37];
   begin
      for N of Nat_List'[1, 7, 23, 67] loop
         declare
            X : Complex_Array (0 .. N - 1);
         begin
            for I in X'Range loop
               X (I) := Unit (Long_Float (I) * 0.17);
            end loop;
            for M of Nat_List'[1, 2, 19, 37] loop
               for Case_Index in Starts'Range loop
                  declare
                     Got      : Complex_Array (0 .. M - 1) := [others => Zero];
                     Expected : Complex_Array (0 .. M - 1) := [others => Zero];
                     Scratch  :
                       Complex_Array (0 .. Fast.Czt_Scratch_Len (N, M) - 1) :=
                         [others => Zero];
                     Limit    : constant Long_Float :=
                       32.0 * Long_Float (N * N * (M + 1)) * Eps64;
                  begin
                     Assert
                       (Spiral.Czt_Spiral
                          (X,
                           Unit (Starts (Case_Index)),
                           Unit (-Steps (Case_Index)),
                           Got,
                           Scratch)
                          .Ok,
                        "spiral on the circle");
                     Assert
                       (Fast.Czt
                          (X,
                           Help.From_F64 (Starts (Case_Index)),
                           Help.From_F64 (Steps (Case_Index)),
                           Expected,
                           Scratch)
                          .Ok,
                        "czt on the circle");
                     for K in Got'Range loop
                        Assert
                          (Close (Got (K), Expected (K), Limit),
                           "spiral and czt differ");
                     end loop;
                  end;
               end loop;
            end loop;
         end;
      end loop;
   end Spiral_Circle;

   --  Rust impulses: the spiral of an impulse is a power series.
   procedure Spiral_Impulse is
      Ws : constant array (1 .. 3) of Long_Float := [0.5, 1.0, 1.25];
   begin
      for N of Nat_List'[5, 11, 29] loop
         for Index of Nat_List'[0, 1, N - 1] loop
            for M of Nat_List'[3, 7, 11] loop
               for W of Ws loop
                  declare
                     X       : Complex_Array (0 .. N - 1) := [others => Zero];
                     Output  : Complex_Array (0 .. M - 1) := [others => Zero];
                     Scratch : Complex_Array (0 .. M - 1) := [others => Zero];
                  begin
                     X (Index) := One;
                     Assert
                       (Spiral.Czt_Spiral
                          (X,
                           (Re => 0.0, Im => 2.0),
                           (Re => Help.From_F64 (W), Im => 0.0),
                           Output,
                           Scratch)
                          .Ok,
                        "impulse");
                     for K in Output'Range loop
                        declare
                           Radius : constant Long_Float :=
                             ((W**K) / 2.0)**Index;
                           R      : constant Real := Help.From_F64 (Radius);
                           Want   : constant Complex :=
                             (case Index mod 4 is
                                when 0      => (Re => R, Im => 0.0),
                                when 1      => (Re => 0.0, Im => -R),
                                when 2      => (Re => -R, Im => 0.0),
                                when others => (Re => 0.0, Im => R));
                           Limit  : constant Long_Float :=
                             8.0
                             * Long_Float (N * (M + 1))
                             * Eps64
                             * Long_Float'Max (Radius, 1.0);
                        begin
                           Assert
                             (Close (Output (K), Want, Limit),
                              "impulse value");
                        end;
                     end loop;
                  end;
               end loop;
            end loop;
         end loop;
      end loop;
   end Spiral_Impulse;

   --  Rust invalid_arguments_name_the_argument_and_keep_output.
   procedure Spiral_Errors is
      Bad     : constant Complex_Array (1 .. 5) :=
        [Zero,
         (Re => Nan, Im => 0.0),
         (Re => 0.0, Im => Inf),
         (Re => -Inf, Im => 1.0),
         (Re => 1.0, Im => Nan)];
      Output  : Complex_Array (0 .. 2) := [others => Sentinel];
      Scratch : Complex_Array (0 .. 3) := [others => Zero];
      Empty   : Complex_Array (1 .. 0) := [others => Zero];
      Spare   : Complex_Array (1 .. 0) := [others => Zero];
   begin
      for B of Bad loop
         Assert
           (Named (Spiral.Czt_Spiral ([One], B, One, Output, Scratch), "a"),
            "a is named");
         Assert
           (Named (Spiral.Czt_Spiral ([One], One, B, Output, Scratch), "w"),
            "w is named");
         Assert (Output = [0 .. 2 => Sentinel], "output is unchanged");
      end loop;
      Assert
        (Named (Spiral.Czt_Spiral (Empty, One, One, Output, Scratch), "x"),
         "empty x");
      for B of Bad loop
         if B /= Zero then
            Assert
              (Named (Spiral.Czt_Spiral ([B], One, One, Output, Scratch), "x"),
               "x is named");
         end if;
      end loop;
      for Len in 0 .. 2 loop
         Assert
           (Spiral.Czt_Spiral ([One], One, One, Output, Scratch (0 .. Len - 1))
            = Failed (Length_Error ("scratch", 3, Len)),
            "scratch length");
         Assert (Output = [0 .. 2 => Sentinel], "output is unchanged");
      end loop;
      Assert
        (Spiral.Czt_Spiral ([One], One, One, Empty, Spare).Ok,
         "an empty output is valid");
   end Spiral_Errors;

   --  Rust extremes: overflow of a power, a term or a sum.
   procedure Spiral_Extremes is
      Huge    : constant Complex := (Re => Real'Last, Im => 0.0);
      Tiny    : constant Complex := (Re => Real'Succ (0.0), Im => 0.0);
      Small   : constant Complex :=
        (Re => Help.From_F64 (1.0 / Help.To_F64 (Real'Last)), Im => 0.0);
      Output  : Complex_Array (0 .. 3) := [others => One];
      Scratch : Complex_Array (0 .. 4) := [others => Zero];
      Over    : constant Outcome := Failed (Overflow_Error ("czt_spiral"));
      One_Out : Complex_Array (0 .. 0) := [others => Zero];
      Four    : Complex_Array (0 .. 3) := [others => Zero];
      Spare   : Complex_Array (0 .. 3) := [others => Zero];
   begin
      Assert
        (Spiral.Czt_Spiral ([One, One], Tiny, One, Output, Scratch) = Over,
         "inverse");
      Assert
        (Spiral.Czt_Spiral ([One, One], One, Huge, Output, Scratch) = Over,
         "power");
      Assert
        (Spiral.Czt_Spiral ([Huge, Huge], One, One, Output, Scratch) = Over,
         "sum");
      Assert
        (Spiral.Czt_Spiral ([One, One, One], Small, One, Output, Scratch)
         = Over,
         "small a");
      Assert (Output = [0 .. 3 => One], "output is unchanged");
      --  A one-sample signal needs no inverse or power.
      Assert
        (Spiral.Czt_Spiral ([One], Tiny, Huge, Output, Scratch).Ok,
         "one sample");
      Assert (Output = [0 .. 3 => One], "one sample value");
      --  Scaling the inverse must not square an extreme component.
      Assert
        (Spiral.Czt_Spiral ([Zero, One], Huge, One, One_Out, Spare (0 .. 0)).Ok
         and then One_Out (0).Re > 0.0,
         "scaled inverse");
      Assert
        (Spiral.Czt_Spiral ([One, One], One, Tiny, Four, Spare).Ok
         and then (for all V of Four =>
                     Help.Is_Finite (V.Re) and then Help.Is_Finite (V.Im)),
         "tiny w");
   end Spiral_Extremes;

   procedure Spiral_Rules is
   begin
      Spiral_Errors;
      Spiral_Extremes;
      Spiral_Circle;
      Spiral_Impulse;
   end Spiral_Rules;

   --  Rust invalid_arguments_name_the_rule_and_keep_output.
   procedure Zoom_Errors is
      type Case_Row is record
         Low, High, Rate : Real;
         Low_Rule        : Boolean;
         Rate_Rule       : Boolean;
      end record;
      Cases   : constant array (1 .. 11) of Case_Row :=
        [(-1.0, 2.0, 4.0, True, False),
         (Nan, 2.0, 4.0, True, False),
         (1.0, 1.0, 4.0, False, False),
         (2.0, 1.0, 4.0, False, False),
         (1.0, Inf, 4.0, False, False),
         (1.0, Nan, 4.0, False, False),
         (1.0, 2.0, 0.0, False, True),
         (1.0, 2.0, -1.0, False, True),
         (1.0, 2.0, Nan, False, True),
         (1.0, 2.0, Inf, False, True),
         (1.0, 2.0, 1.0, False, False)];
      Output  : Complex_Array (0 .. 2) := [others => Sentinel];
      Scratch : Complex_Array (0 .. 16) := [others => Zero];
      Empty_C : Complex_Array (1 .. 0) := [others => Zero];
      Spare_C : Complex_Array (1 .. 0) := [others => Zero];
      Empty_R : constant Real_Array (1 .. 0) := [others => 0.0];
      Freqs   : Real_Array (0 .. 2) := [others => 7.0];
   begin
      for C of Cases loop
         Assert
           (Named
              (Zoom.Zoom_Fft
                 ([1.0], C.Low, C.High, C.Rate, True, Output, Scratch),
               (if C.Low_Rule
                then "low"
                elsif C.Rate_Rule
                then "rate"
                else "high")),
            "the zoom rule is named");
         Assert (Output = [0 .. 2 => Sentinel], "output is unchanged");
      end loop;
      Assert
        (Named
           (Zoom.Zoom_Fft (Empty_R, 0.0, 1.0, 1.0, False, Output, Scratch),
            "x"),
         "empty x");
      Assert
        (Named
           (Zoom.Zoom_Fft ([Nan], 0.0, 1.0, 1.0, False, Output, Scratch), "x"),
         "NaN x");
      Assert
        (Named
           (Zoom.Zoom_Fft ([Inf], 0.0, 1.0, 1.0, False, Output, Scratch), "x"),
         "infinite x");
      for Len in 0 .. 8 loop
         Assert
           (Named
              (Zoom.Zoom_Fft
                 ([1.0], 0.0, 1.0, 1.0, True, Output, Scratch (0 .. Len - 1)),
               "scratch"),
            "scratch is named");
         Assert (Output = [0 .. 2 => Sentinel], "output is unchanged");
      end loop;
      Assert
        (Zoom.Zoom_Fft ([1.0], 0.0, 1.0, 1.0, True, Output, Scratch (0 .. 8))
           .Ok,
         "exact scratch");
      Assert
        (Zoom.Zoom_Fft ([1.0], 0.0, 1.0, 1.0, True, Empty_C, Spare_C).Ok,
         "empty output");
      Assert
        (Named (Zoom.Band_Frequencies (-1.0, 2.0, True, Freqs), "low"),
         "band low");
      Assert
        (Named (Zoom.Band_Frequencies (Inf, 2.0, True, Freqs), "low"),
         "band inf");
      Assert
        (Named (Zoom.Band_Frequencies (0.0, Nan, True, Freqs), "high"),
         "band nan");
      Assert
        (Named (Zoom.Band_Frequencies (0.0, 0.0, True, Freqs), "high"),
         "band equal");
      Assert (Freqs = [0 .. 2 => 7.0], "frequencies are unchanged");
   end Zoom_Errors;

   --  Rust sine_between_fft_bins_peaks_at_the_band_frequency.
   procedure Zoom_Peaks is
   begin
      for N of Nat_List'[63, 127, 257] loop
         for Last in Boolean loop
            declare
               M       : constant Natural := (if Last then 41 else 40);
               X       : Real_Array (0 .. N - 1);
               Output  : Complex_Array (0 .. M - 1) := [others => Zero];
               Scratch :
                 Complex_Array (0 .. N + Fast.Czt_Scratch_Len (N, M) - 1) :=
                   [others => Zero];
               Best    : Natural := 0;
               Power   : Long_Float := -1.0;
            begin
               for I in X'Range loop
                  X (I) :=
                    Sin64
                      (2.0
                       * Ada.Numerics.Pi
                       * 12.5
                       * Long_Float (I)
                       / Long_Float (N));
               end loop;
               Assert
                 (Zoom.Zoom_Fft
                    (X, 12.0, 13.0, Real (N), Last, Output, Scratch)
                    .Ok,
                  "zoom peak");
               for K in Output'Range loop
                  declare
                     P : constant Long_Float :=
                       Help.To_F64 (Output (K).Re)
                       **2
                       + Help.To_F64 (Output (K).Im)**2;
                  begin
                     if P > Power then
                        Power := P;
                        Best := K;
                     end if;
                  end;
               end loop;
               Assert (Best = 20, "the peak is at the band centre");
            end;
         end loop;
      end loop;
   end Zoom_Peaks;

   --  Rust other_sizes_agree_with_direct_sums_and_frequency_grid.
   procedure Zoom_Direct is
      --  Float: the rounded start and step move the phase of 67 samples. The
      --  largest difference is 4.5e-5, and the Rust f32 code has the same.
      Zoom_Bound : constant Long_Float :=
        (if Real'Digits > 10 then 1.0E-11 else 1.0E-4);
   begin
      for N of Nat_List'[1, 7, 23, 67] loop
         for M of Nat_List'[1, 2, 3, 19, 37] loop
            for Last in Boolean loop
               declare
                  X       : Real_Array (0 .. N - 1);
                  Z       : Complex_Array (0 .. N - 1);
                  Got     : Complex_Array (0 .. M - 1) := [others => Zero];
                  Freqs   : Real_Array (0 .. M - 1) := [others => 0.0];
                  Scratch :
                    Complex_Array (0 .. N + Fast.Czt_Scratch_Len (N, M) - 1) :=
                      [others => Zero];
               begin
                  for I in X'Range loop
                     X (I) := Cos64 (Long_Float (I));
                     Z (I) := (Re => X (I), Im => 0.0);
                  end loop;
                  Assert
                    (Zoom.Zoom_Fft (X, 0.7, 6.0, 8.0, Last, Got, Scratch).Ok,
                     "zoom grid");
                  Assert
                    (Zoom.Band_Frequencies (0.7, 6.0, Last, Freqs).Ok,
                     "frequency grid");
                  for K in Freqs'Range loop
                     Assert
                       (Close_To_Sum
                          (Got (K),
                           Z,
                           Help.To_F64 (Freqs (K)) / 8.0,
                           1,
                           Zoom_Bound),
                        "zoom and direct sum differ");
                  end loop;
                  Assert (Freqs (0) = Help.From_F64 (0.7), "first frequency");
                  if Last and then M > 1 then
                     Assert (Freqs (M - 1) = 6.0, "last frequency");
                  end if;
                  if not Last then
                     Assert (Freqs (M - 1) < 6.0, "open end");
                  end if;
               end;
            end loop;
         end loop;
      end loop;
   end Zoom_Direct;

   procedure Zoom_Rules is
   begin
      Zoom_Errors;
      Zoom_Peaks;
      Zoom_Direct;
   end Zoom_Rules;

   --  Rust given_reciprocal_length_frft_matches_dft_and_inverse.
   procedure Band_Frft is
      Bound : constant Long_Float := Loose (2.0E-11);
   begin
      for N in 1 .. 35 loop
         declare
            X        : Complex_Array (0 .. N - 1);
            Actual   : Complex_Array (0 .. N - 1) := [others => Zero];
            Expected : Complex_Array (0 .. N - 1) := [others => Zero];
            Scratch  : Complex_Array (0 .. 1023) := [others => Zero];
            Alpha    : constant Real := Help.From_F64 (1.0 / Long_Float (N));
         begin
            for J in X'Range loop
               X (J) :=
                 (Re => Sin64 (Long_Float (J)), Im => Cos64 (Long_Float (J)));
            end loop;
            Assert (Band.Frft (X, Alpha, Actual, Scratch).Ok, "frft");
            for K in X'Range loop
               Assert
                 (Close_To_Sum (Actual (K), X, Help.To_F64 (Alpha), K, Bound),
                  "frft differs");
            end loop;
            Assert
              (Band.Frft_Inverse (Actual, Expected, Scratch).Ok, "inverse");
            for K in X'Range loop
               Assert (Close (X (K), Expected (K), Bound), "inverse differs");
            end loop;
            Assert (Band.Frft (X, -0.173, Actual, Scratch).Ok, "frft minus");
            for K in X'Range loop
               Assert
                 (Close_To_Sum (Actual (K), X, Help.To_F64 (-0.173), K, Bound),
                  "minus differs");
            end loop;
         end;
      end loop;
   end Band_Frft;

   --  Rust given_empty_outputs_and_bad_shapes_errors_are_atomic.
   procedure Band_Errors is
      X       : constant Complex_Array (0 .. 2) := [others => One];
      Output  : Complex_Array (0 .. 3) := [others => Sentinel];
      Scratch : Complex_Array (0 .. 63) := [others => Zero];
      Empty_C : Complex_Array (1 .. 0) := [others => Zero];
      Spare_C : Complex_Array (1 .. 0) := [others => Zero];
      Empty_R : constant Real_Array (1 .. 0) := [others => 0.0];
   begin
      Assert (Named (Band.Frft (X, Nan, Output, Scratch), "alpha"), "alpha");
      Assert
        (Named (Band.Frft (X, 2.0, Output, Scratch), "alpha"), "alpha range");
      Assert
        (Named (Band.Frft_Inverse (X, Output, Scratch), "out"), "out length");
      Assert
        (Named (Band.Dtft_Band_Real ([Inf], 0.0, 0.1, Output, Scratch), "x"),
         "infinite x");
      Assert
        (Named
           (Band.Dtft_Band_Real ([1.0], 0.0, 0.1, Output, Empty_C), "scratch"),
         "scratch");
      Assert (Output = [0 .. 3 => Sentinel], "output is unchanged");
      Assert
        (Band.Dtft_Band_Real ([1.0], 0.0, 0.1, Empty_C, Spare_C).Ok,
         "empty output");
      Assert
        (Named
           (Band.Dtft_Band_Real (Empty_R, 0.0, 0.1, Empty_C, Spare_C), "x"),
         "empty x");
      Assert
        (Named (Band.Dtft_Band_Real ([Nan], 0.0, 0.1, Empty_C, Spare_C), "x"),
         "NaN x with an empty output");
      Assert
        (Named (Band.Dtft_Band (X, 2.0, 0.1, Empty_C, Spare_C), "start"),
         "start with an empty output");
   end Band_Errors;

   procedure Band_Rules is
      Real_X  : constant Real_Array (0 .. 2) := [1.0, 2.0, -3.0];
      Cplx_X  : constant Complex_Array (0 .. 2) :=
        [(1.0, 0.0), (2.0, 0.0), (-3.0, 0.0)];
      A       : Complex_Array (0 .. 6) := [others => Zero];
      B       : Complex_Array (0 .. 6) := [others => Zero];
      Scratch : Complex_Array (0 .. 127) := [others => Zero];
   begin
      Band_Frft;
      Band_Errors;
      Assert (Band.Dtft_Band_Real (Real_X, 0.2, 0.1, A, Scratch).Ok, "real");
      Assert (Band.Dtft_Band (Cplx_X, 0.2, 0.1, B, Scratch).Ok, "complex");
      Assert (A = B, "real and complex samples give the same bits");
      Assert (Band.Count (7) = 7.0, "count");
   end Band_Rules;

   --  The variance of one output, summed from its definition.
   function Direct_Variance
     (Sigma : Complex_Array; Start, Step : Long_Float; K : Natural)
      return Variance
   is
      package M renames Ada.Numerics.Long_Elementary_Functions;
      Re  : Long_Float := 0.0;
      Im  : Long_Float := 0.0;
      Cov : Long_Float := 0.0;
   begin
      for J in Sigma'Range loop
         declare
            Phase : constant Long_Float :=
              -2.0
              * Ada.Numerics.Pi
              * Long_Float (J - Sigma'First)
              * (Start + Long_Float (K) * Step);
            S     : constant Long_Float := M.Sin (Phase);
            C     : constant Long_Float := M.Cos (Phase);
            Sr    : constant Long_Float := Help.To_F64 (Sigma (J).Re);
            Si    : constant Long_Float := Help.To_F64 (Sigma (J).Im);
         begin
            Re := Re + C * C * Sr * Sr + S * S * Si * Si;
            Im := Im + S * S * Sr * Sr + C * C * Si * Si;
            Cov := Cov + S * C * (Sr * Sr - Si * Si);
         end;
      end loop;
      return
        (Re  => Help.From_F64 (Re),
         Im  => Help.From_F64 (Im),
         Cov => Help.From_F64 (Cov));
   end Direct_Variance;

   procedure Check_Variance
     (Value, Plain : Complex_Array;
      Got          : Variance_Array;
      Sigma        : Complex_Array;
      Start, Step  : Long_Float)
   is
      Bound : constant Long_Float := Loose (1.0E-12);
   begin
      Assert (Value = Plain, "the values keep the bits of the plain function");
      for K in Got'Range loop
         declare
            Want : constant Variance :=
              Direct_Variance (Sigma, Start, Step, K - Got'First);
         begin
            Assert
              (Near (Got (K).Re, Want.Re, Bound)
               and then Near (Got (K).Im, Want.Im, Bound)
               and then Near (Got (K).Cov, Want.Cov, Bound),
               "a variance differs from the direct sum");
         end;
      end loop;
   end Check_Variance;

   Zero_Variance : constant Variance := (Re => 0.0, Im => 0.0, Cov => 0.0);

   --  One mode of Uncertainty_Values: the plain call and the call with
   --  uncertainties, and the comparison.
   procedure Uncertainty_Mode (Mode : Natural) is
      X        : constant Complex_Array (0 .. 2) :=
        [(1.0, -0.5), (2.0, 0.1), (-3.0, 2.0)];
      Sigma    : constant Complex_Array (0 .. 2) :=
        [(0.2, 0.1), (0.1, 0.3), (0.4, 0.2)];
      Real_X   : constant Real_Array (0 .. 2) := [1.0, 2.0, -3.0];
      Real_S   : constant Real_Array (0 .. 2) := [0.2, 0.1, 0.4];
      Real_C   : constant Complex_Array (0 .. 2) :=
        [(0.2, 0.0), (0.1, 0.0), (0.4, 0.0)];
      Value    : Complex_Array (0 .. 6) := [others => Zero];
      Plain    : Complex_Array (0 .. 6) := [others => Zero];
      Var      : Variance_Array (0 .. 6) := [others => Zero_Variance];
      Scratch  : Complex_Array (0 .. 127) := [others => Zero];
      Start    : constant Real := (if Mode = 1 then 0.0 else 0.2);
      Step     : constant Real := (if Mode = 1 then -0.31 else 0.1);
      Done     : Outcome;
      Plain_Ok : Outcome;
   begin
      case Mode is
         when 0      =>
            Plain_Ok := Fast.Czt (X, Start, Step, Plain, Scratch);
            Done := Uncert.Czt_U (X, Sigma, Start, Step, Value, Var, Scratch);

         when 1      =>
            Plain_Ok := Band.Frft (X, Step, Plain, Scratch);
            Done := Uncert.Frft_U (X, Sigma, Step, Value, Var, Scratch);

         when 2      =>
            Plain_Ok := Band.Dtft_Band (X, Start, Step, Plain, Scratch);
            Done :=
              Uncert.Dtft_Band_U (X, Sigma, Start, Step, Value, Var, Scratch);

         when 3      =>
            Plain_Ok :=
              Band.Dtft_Band_Real (Real_X, Start, Step, Plain, Scratch);
            Done :=
              Uncert.Dtft_Band_Real_U
                (Real_X, Real_S, Start, Step, Value, Var, Scratch);

         when others =>
            Plain_Ok :=
              Zoom.Zoom_Fft (Real_X, 2.0, 9.0, 10.0, False, Plain, Scratch);
            Done :=
              Uncert.Zoom_Fft_U
                (Real_X, Real_S, 2.0, 9.0, 10.0, False, Value, Var, Scratch);
      end case;
      Assert (Plain_Ok.Ok and then Done.Ok, "the calls succeed");
      Check_Variance
        (Value,
         Plain,
         Var,
         (if Mode < 3 then Sigma else Real_C),
         (if Mode = 4 then 0.2 else Help.To_F64 (Start)),
         (if Mode = 4 then 0.7 / 7.0 else Help.To_F64 (Step)));
   end Uncertainty_Mode;

   --  Rust given_uncertainties_all_variants_match_direct_squares_and_value_bits
   --  and given_exact_scratch_sizes_and_closed_zoom_uncertainty.
   procedure Uncertainty_Values is
      Real_X : constant Real_Array (0 .. 2) := [1.0, 2.0, -3.0];
      Real_S : constant Real_Array (0 .. 2) := [0.2, 0.1, 0.4];
      Real_C : constant Complex_Array (0 .. 2) :=
        [(0.2, 0.0), (0.1, 0.0), (0.4, 0.0)];
      Value  : Complex_Array (0 .. 6) := [others => Zero];
      Plain  : Complex_Array (0 .. 6) := [others => Zero];
      Var    : Variance_Array (0 .. 6) := [others => Zero_Variance];
      Work   : Complex_Array (0 .. 41) := [others => Zero];
   begin
      for Mode in 0 .. 4 loop
         Uncertainty_Mode (Mode);
      end loop;
      Assert
        (Uncert.Zoom_Fft_U
           (Real_X, Real_S, 1.0, 4.0, 8.0, True, Value, Var, Work)
           .Ok,
         "closed zoom, exact scratch");
      Assert
        (Zoom.Zoom_Fft (Real_X, 1.0, 4.0, 8.0, True, Plain, Work).Ok,
         "plain zoom");
      Check_Variance (Value, Plain, Var, Real_C, 0.125, 0.0625);
      Assert
        (Named
           (Uncert.Zoom_Fft_U
              (Real_X,
               Real_S,
               1.0,
               4.0,
               8.0,
               True,
               Value,
               Var,
               Work (0 .. 40)),
            "scratch"),
         "one item short");
   end Uncertainty_Values;

   --  Rust given_bad_std_dev_errors_name_argument_and_preserve_outputs.
   procedure Uncertainty_Errors is
      X       : constant Complex_Array (0 .. 2) := [others => One];
      Empty   : Complex_Array (1 .. 0) := [others => Zero];
      Spare   : Complex_Array (1 .. 0) := [others => Zero];
      Marker  : constant Complex := (Re => 9.0, Im => 8.0);
      Output  : Complex_Array (0 .. 3) := [others => Marker];
      Var     : Variance_Array (0 .. 3) := [others => (1.0, 2.0, 3.0)];
      Scratch : Complex_Array (0 .. 63) := [others => Zero];

      procedure Check_Bad (Bad : Complex_Array) is
         Real_Bad : Real_Array (Bad'Range);
      begin
         Assert
           (Named
              (Uncert.Czt_U (X, Bad, 0.0, 0.1, Output, Var, Scratch),
               "std_dev"),
            "czt_u");
         Assert
           (Named
              (Uncert.Frft_U (X, Bad, 0.1, Output, Var, Scratch), "std_dev"),
            "frft_u");
         Assert
           (Named
              (Uncert.Dtft_Band_U (X, Bad, 0.0, 0.1, Output, Var, Scratch),
               "std_dev"),
            "dtft_band_u");
         Assert (Output = [0 .. 3 => Marker], "output is unchanged");
         for I in Bad'Range loop
            Real_Bad (I) :=
              (if Help.Is_Finite (Bad (I).Im) then Bad (I).Re else Nan);
         end loop;
         Assert
           (Named
              (Uncert.Zoom_Fft_U
                 ([1.0, 1.0, 1.0],
                  Real_Bad,
                  0.0,
                  1.0,
                  2.0,
                  False,
                  Output,
                  Var,
                  Scratch),
               "std_dev"),
            "zoom_fft_u");
      end Check_Bad;
   begin
      Check_Bad (Empty);
      Check_Bad ([Zero, Zero]);
      Check_Bad ([(Re => -1.0, Im => 0.0)]);
      Check_Bad ([(Re => 0.0, Im => Nan)]);
      Check_Bad ([(Re => Inf, Im => 0.0)]);
      Assert
        (Named
           (Uncert.Czt_U (X, [Zero], 0.0, 0.1, Output, Var (0 .. 2), Scratch),
            "variance"),
         "variance length");
      Assert
        (Named
           (Uncert.Czt_U (X, [Zero], 0.0, 0.1, Output, Var, Spare), "scratch"),
         "scratch");
      Assert (Output = [0 .. 3 => Marker], "output is unchanged");
      declare
         No_Var : Variance_Array (1 .. 0) := [others => Zero_Variance];
      begin
         Assert
           (Uncert.Czt_U (X, [Zero], 0.0, 0.1, Empty, No_Var, Spare).Ok,
            "empty output");
      end;
   end Uncertainty_Errors;

   --  Rust given_zero_or_broadcast_uncertainty_and_unresolved_amplitude.
   procedure Uncertainty_Broadcast is
      X       : constant Complex_Array (0 .. 2) := [others => One];
      Output  : Complex_Array (0 .. 2) := [others => Zero];
      Var     : Variance_Array (0 .. 2) := [others => (1.0, 1.0, 1.0)];
      Scratch : Complex_Array (0 .. 63) := [others => Zero];
      Bound   : constant Long_Float := Loose (1.0E-12);
      One_Out : Complex_Array (0 .. 0) := [others => Zero];
      One_Var : Variance_Array (0 .. 0) := [others => Zero_Variance];
      Work    : Complex_Array (0 .. 3) := [others => Zero];
   begin
      Assert
        (Uncert.Czt_U (X, [Zero], 0.1, 0.2, Output, Var, Scratch).Ok, "zero");
      Assert ((for all V of Var => V = Zero_Variance), "zero uncertainty");
      Assert
        (Uncert.Czt_U (X, [(0.2, 0.2)], 0.1, 0.2, Output, Var, Scratch).Ok,
         "broadcast");
      Assert
        ((for all V of Var =>
            Near (V.Re, 0.12, Bound) and then Near (V.Cov, 0.0, Bound)),
         "broadcast variance");
      declare
         Zero_Value : constant Uncert.Amplitude_Phase :=
           Uncert.Amplitude_Phase_U (Zero, Var (0));
         Result     : constant Uncert.Amplitude_Phase :=
           Uncert.Amplitude_Phase_U ((10.0, 0.0), Var (0));
         Root       : constant Long_Float :=
           Ada.Numerics.Long_Elementary_Functions.Sqrt (0.12);
      begin
         Assert
           (not Zero_Value.Ok
            and then Named (Failed (Zero_Value.Failure), "value"),
            "zero within its uncertainty");
         Assert (Result.Ok, "amplitude and phase");
         Assert
           (Czt_Replay.Within
              (Help.To_F64 (Result.Amplitude), Root, Bound * 1.0E+2)
            and then Czt_Replay.Within
                       (Help.To_F64 (Result.Phase),
                        Root / 10.0,
                        Bound * 1.0E+2),
            "amplitude and phase values");
      end;
      Assert
        (Uncert.Czt_U
           ([(2.0, 0.0)], [(0.1, 0.2)], 0.0, 0.1, One_Out, One_Var, Work)
           .Ok,
         "czt_u example");
      Assert (Near (One_Var (0).Re, 0.01, Bound), "variance of the example");
      declare
         Phase   : constant Uncert.Amplitude_Phase :=
           Uncert.Amplitude_Phase_U ((10.0, 0.0), (0.01, 0.04, 0.0));
         Bad_Cov : constant Uncert.Amplitude_Phase :=
           Uncert.Amplitude_Phase_U ((10.0, 0.0), (0.01, 0.04, 1.0));
         Bad_Val : constant Uncert.Amplitude_Phase :=
           Uncert.Amplitude_Phase_U ((Nan, 0.0), (0.01, 0.04, 0.0));
      begin
         Assert
           (Phase.Ok
            and then Near (Phase.Amplitude, 0.1, Bound)
            and then Near (Phase.Phase, 0.02, Bound),
            "amplitude example");
         Assert
           (not Bad_Cov.Ok
            and then Named (Failed (Bad_Cov.Failure), "variance"),
            "covariance rule");
         Assert
           (not Bad_Val.Ok and then Named (Failed (Bad_Val.Failure), "value"),
            "nonfinite value");
      end;
   end Uncertainty_Broadcast;

   procedure Uncertainty_Rules is
   begin
      Uncertainty_Values;
      Uncertainty_Errors;
      Uncertainty_Broadcast;
   end Uncertainty_Rules;

   --  Given the independent mpmath rows of tests/sverif/generated/
   --  fresh_points.tsv, the variance and phase functions match them.
   procedure Replay_Extensions is
      Data      : constant Table := Read (Fresh_Path);
      Epsilon   : constant Long_Float := Long_Float (Real'Epsilon);
      Variances : Natural := 0;
      Phases    : Natural := 0;

      --  Each value, variance and covariance of one row is within Limit.
      procedure Check_Row
        (Output : Complex_Array;
         Var    : Variance_Array;
         Expect : Field_Vectors.Vector;
         Limit  : Long_Float)
      is
         M : constant Natural := Output'Length;
      begin
         Assert (Natural (Expect.Length) = 5 * M, "expected length");
         for K in 0 .. M - 1 loop
            Assert
              (Czt_Replay.Within
                 (Help.To_F64 (Output (K).Re),
                  Number (Field (Expect, 2 * K + 1)),
                  Limit)
               and then Czt_Replay.Within
                          (Help.To_F64 (Output (K).Im),
                           Number (Field (Expect, 2 * K + 2)),
                           Limit)
               and then Czt_Replay.Within
                          (Help.To_F64 (Var (K).Re),
                           Number (Field (Expect, 2 * M + 3 * K + 1)),
                           Limit)
               and then Czt_Replay.Within
                          (Help.To_F64 (Var (K).Im),
                           Number (Field (Expect, 2 * M + 3 * K + 2)),
                           Limit)
               and then Czt_Replay.Within
                          (Help.To_F64 (Var (K).Cov),
                           Number (Field (Expect, 2 * M + 3 * K + 3)),
                           Limit),
               "a value or variance is outside the limit");
         end loop;
      end Check_Row;

      procedure Variance_Row (Row : Field_Vectors.Vector; Name : String) is
         Args    : constant Field_Vectors.Vector :=
           Split (Field (Row, 2), ';');
         Start   : constant Real :=
           Help.From_F64 (Number (Field_Of (Args, 1)));
         Step    : constant Real :=
           Help.From_F64 (Number (Field_Of (Args, 2)));
         M       : constant Natural := Natural'Value (Field_Of (Args, 3));
         X       : constant Complex_Array := Signal_Of (Field_Of (Args, 4));
         Sigma   : constant Complex_Array := Signal_Of (Field_Of (Args, 5));
         Real_X  : Real_Array (X'Range);
         Real_S  : Real_Array (X'Range);
         Output  : Complex_Array (0 .. M - 1) := [others => Zero];
         Var     : Variance_Array (0 .. M - 1) := [others => Zero_Variance];
         Scratch :
           Complex_Array
             (0 .. X'Length + M + Fast.Czt_Scratch_Len (X'Length, M) - 1) :=
             [others => Zero];
         Done    : Outcome;
         Limit   : constant Long_Float :=
           Czt_Replay.Limit
             (32.0 * Long_Float (M + 1),
              X'Length,
              Epsilon,
              Long_Float'Max (1.0, Number (Field (Row, 5))));
      begin
         for I in X'Range loop
            Real_X (I) := X (I).Re;
            Real_S (I) := Sigma (I).Re;
         end loop;
         if Name = "czt_u" then
            Done := Uncert.Czt_U (X, Sigma, Start, Step, Output, Var, Scratch);
         elsif Name = "frft_u" then
            Done := Uncert.Frft_U (X, Sigma, Step, Output, Var, Scratch);
         elsif Name = "dtft_band_u" then
            Done :=
              Uncert.Dtft_Band_U (X, Sigma, Start, Step, Output, Var, Scratch);
         elsif Name = "dtft_band_real_u" then
            Done :=
              Uncert.Dtft_Band_Real_U
                (Real_X, Real_S, Start, Step, Output, Var, Scratch);
         else
            Done :=
              Uncert.Zoom_Fft_U
                (Real_X,
                 Real_S,
                 Start,
                 Help.From_F64
                   (Number (Field_Of (Args, 1))
                    + Long_Float (M) * Number (Field_Of (Args, 2))),
                 1.0,
                 False,
                 Output,
                 Var,
                 Scratch);
         end if;
         Assert (Done.Ok, "the variance row is valid: " & Name);
         Check_Row (Output, Var, Czt_Replay.List (Field (Row, 3)), Limit);
         Variances := Variances + 1;
      end Variance_Row;
   begin
      for Row of Data.Rows loop
         declare
            Name : constant String := Field (Row, 1);
         begin
            if Name = "czt_u"
              or else Name = "frft_u"
              or else Name = "dtft_band_u"
              or else Name = "dtft_band_real_u"
              or else Name = "zoom_fft_u"
            then
               Variance_Row (Row, Name);
            elsif Name = "amplitude_phase_u" then
               declare
                  Args   : constant Field_Vectors.Vector :=
                    Split (Field (Row, 2), ';');
                  Expect : constant Field_Vectors.Vector :=
                    Czt_Replay.List (Field (Row, 3));
                  Result : constant Uncert.Amplitude_Phase :=
                    Uncert.Amplitude_Phase_U
                      ((Re => Help.From_F64 (Number (Field_Of (Args, 1))),
                        Im => Help.From_F64 (Number (Field_Of (Args, 2)))),
                       (Re  => Help.From_F64 (Number (Field_Of (Args, 3))),
                        Im  => Help.From_F64 (Number (Field_Of (Args, 4))),
                        Cov => Help.From_F64 (Number (Field_Of (Args, 5)))));
               begin
                  Assert (Result.Ok, "the phase row is valid");
                  Assert
                    (Czt_Replay.Within
                       (Help.To_F64 (Result.Amplitude),
                        Number (Field (Expect, 1)),
                        64.0 * Epsilon)
                     and then Czt_Replay.Within
                                (Help.To_F64 (Result.Phase),
                                 Number (Field (Expect, 2)),
                                 64.0 * Epsilon),
                     "amplitude or phase is outside the limit");
                  Phases := Phases + 1;
               end;
            end if;
         end;
      end loop;
      Assert
        (Variances >= 100 and then Phases >= 20, "extension row coverage");
   end Replay_Extensions;

end Czt_Transform_Tests;
