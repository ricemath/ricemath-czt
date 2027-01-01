with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Czt;
with Ricemath_Czt.Generic_Types;
with Ricemath_Czt.Generic_Float;
with Czt_Fixture;
with Czt_Replay;
with Czt_Transform_Tests;
with Ricemath_Czt.Generic_Direct;
with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Band;
with Ricemath_Czt.Generic_Spiral;
with Ricemath_Czt.Generic_Uncertainty;
with Ricemath_Czt.Generic_Zoom;

package body Czt_Tests is

   use AUnit.Assertions;
   use Ricemath_Czt;

   package Float_Types is new Ricemath_Czt.Generic_Types (Float);
   package Long_Types is new Ricemath_Czt.Generic_Types (Long_Float);

   package Float_Help is new Ricemath_Czt.Generic_Float (Float);
   package Long_Help is new Ricemath_Czt.Generic_Float (Long_Float);

   package Float_Direct is new
     Ricemath_Czt.Generic_Direct (Float, Float_Types, Float_Help);
   package Long_Direct is new
     Ricemath_Czt.Generic_Direct (Long_Float, Long_Types, Long_Help);
   package Float_Fast is new
     Ricemath_Czt.Generic_Fast (Float, Float_Types, Float_Help);
   package Long_Fast is new
     Ricemath_Czt.Generic_Fast (Long_Float, Long_Types, Long_Help);

   package Float_Band is new
     Ricemath_Czt.Generic_Band (Float, Float_Types, Float_Help, Float_Fast);
   package Long_Band is new
     Ricemath_Czt.Generic_Band (Long_Float, Long_Types, Long_Help, Long_Fast);
   package Float_Spiral is new
     Ricemath_Czt.Generic_Spiral (Float, Float_Types, Float_Help);
   package Long_Spiral is new
     Ricemath_Czt.Generic_Spiral (Long_Float, Long_Types, Long_Help);
   package Float_Zoom is new
     Ricemath_Czt.Generic_Zoom (Float, Float_Types, Float_Help, Float_Fast);
   package Long_Zoom is new
     Ricemath_Czt.Generic_Zoom (Long_Float, Long_Types, Long_Help, Long_Fast);
   package Float_Uncert is new
     Ricemath_Czt.Generic_Uncertainty
       (Float,
        Float_Types,
        Float_Help,
        Float_Fast,
        Float_Band,
        Float_Zoom);
   package Long_Uncert is new
     Ricemath_Czt.Generic_Uncertainty
       (Long_Float,
        Long_Types,
        Long_Help,
        Long_Fast,
        Long_Band,
        Long_Zoom);

   package Float_Transform is new
     Czt_Transform_Tests
       (Float,
        Float_Types,
        Float_Help,
        Float_Direct,
        Float_Fast,
        Float_Band,
        Float_Spiral,
        Float_Zoom,
        Float_Uncert);
   package Long_Transform is new
     Czt_Transform_Tests
       (Long_Float,
        Long_Types,
        Long_Help,
        Long_Direct,
        Long_Fast,
        Long_Band,
        Long_Spiral,
        Long_Zoom,
        Long_Uncert);

   Values_Path : constant String := "tests/fixtures/values.tsv";

   --  Rust tests/direct.rs czt_direct_replays_the_fixtures (f64 and f32).
   procedure Test_Direct_Replay (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Long_Transform.Replay_Direct;
      Float_Transform.Replay_Direct;
   end Test_Direct_Replay;

   --  Rust tests/fast.rs czt_replays_the_fixtures (f64 and f32).
   procedure Test_Czt_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Replay_Czt;
      Float_Transform.Replay_Czt;
   end Test_Czt_Replay;

   --  Rust input_rules in tests/direct.rs and tests/fast.rs.
   procedure Test_Input_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Input_Rules;
      Float_Transform.Input_Rules;
      Long_Transform.Batch_Rules;
      Float_Transform.Batch_Rules;
   end Test_Input_Rules;

   --  Rust czt_agrees_with_czt_direct_for_lengths_1_to_70 and
   --  czt_keeps_the_phase_for_n_4096 (f64 only).
   procedure Test_Agrees (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Agrees_With_Direct;
   end Test_Agrees;

   --  Rust src/fft.rs table_matches_old_fft_bits.
   procedure Test_Fft (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Fft_Matches_Old_Fft;
      Float_Transform.Fft_Matches_Old_Fft;
   end Test_Fft;

   --  Rust tests/spiral.rs.
   procedure Test_Spiral (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Replay_Spiral;
      Float_Transform.Replay_Spiral;
      Long_Transform.Spiral_Rules;
      Float_Transform.Spiral_Rules;
   end Test_Spiral;

   --  Rust tests/zoom.rs.
   procedure Test_Zoom (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Replay_Zoom;
      Float_Transform.Replay_Zoom;
      Long_Transform.Zoom_Rules;
      Float_Transform.Zoom_Rules;
   end Test_Zoom;

   --  Rust tests/extensions.rs, band and uncertainty parts.
   procedure Test_Extensions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Transform.Band_Rules;
      Float_Transform.Band_Rules;
      Long_Transform.Uncertainty_Rules;
      Float_Transform.Uncertainty_Rules;
      Long_Transform.Replay_Extensions;
      Float_Transform.Replay_Extensions;
   end Test_Extensions;

   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
      Key  : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Key'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("n", "must be at least 1"))
         = "n: must be at least 1",
         "invalid input text");
      Assert
        (Message (Length_Error ("x", 8, 3)) = "x: length 3, expected 8",
         "length text");
      Assert
        (Message (Overflow_Error ("czt")) = "czt: the value does not fit",
         "overflow text");
      Assert
        (Message (Write_Error) = "the writer reported an error", "write text");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Float_Types.Zero.Re = 0.0 and then Float_Types.Zero.Im = 0.0,
         "Float zero");
      Assert
        (Long_Types.Zero.Re = 0.0 and then Long_Types.Zero.Im = 0.0,
         "Long_Float zero");
   end Test_Constants;

   --  The row counts of values.tsv are those of the Go reader and tests.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Czt_Fixture.Table := Czt_Fixture.Read (Values_Path);
   begin
      Assert (Natural (Data.Rows.Length) = 98, "data rows");
      Assert (Czt_Fixture.Column (Data, "scale") = 5, "scale column");
      Assert (Czt_Fixture.Count (Data, "czt") = 32, "czt rows");
      Assert (Czt_Fixture.Count (Data, "czt_spiral") = 18, "spiral rows");
      Assert (Czt_Fixture.Count (Data, "zoom_fft") = 24, "zoom rows");
      Assert (Czt_Fixture.Count (Data, "band_frequencies") = 24, "band rows");
      Assert
        (Natural (Czt_Replay.Rows (Data, "czt").Length) = 32, "Rows of czt");
      Assert (Natural (Czt_Replay.List ("1.5,,-2,").Length) = 2, "List");
   end Test_Row_Counts;

   --  A bad row raises an error that names the line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Data : constant Czt_Fixture.Table := Czt_Fixture.Read (Path);
         begin
            Assert (Natural (Data.Rows.Length) = 0, "not reached");
         end;
      exception
         when E : Czt_Fixture.Fixture_Error =>
            Seen :=
              Ada.Exceptions.Exception_Message (E)
              = Path & ":4: 1 fields, expected 2";
      end;
      Assert (Seen, "the error names the line");
   end Test_Bad_Row;

   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Value : Long_Float;
      Ok    : Boolean;
   begin
      Czt_Fixture.Parse_Float ("nan", Value, Ok);
      Assert (Ok and then Czt_Fixture.Is_Nan (Value), "nan");
      Czt_Fixture.Parse_Float ("-inf", Value, Ok);
      Assert
        (Ok and then Czt_Fixture.Is_Inf (Value) and then Value < 0.0, "-inf");
      Czt_Fixture.Parse_Float ("-", Value, Ok);
      Assert (not Ok, "dash");
      Czt_Fixture.Parse_Float ("1.5e-3", Value, Ok);
      Assert (Ok and then Value = 1.5e-3, "number");
   end Test_Floats;

   --  Each helper agrees with the Go helper on its test values.
   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pi_2 : constant Long_Float := 1.5707963267948966;
      L    : constant Long_Float :=
        Czt_Replay.Limit (Czt_Replay.Czt_Factor, 1, 2.0**(-52), 1.0);
      SC   : constant Long_Help.Sin_Cos_Result := Long_Help.Sin_Cos (Pi_2);
      FS   : constant Float_Help.Sin_Cos_Result :=
        Float_Help.Sin_Cos (Float_Help.From_F64 (Pi_2));
      Inf  : Long_Float;
      Nan  : Long_Float;
      Ok   : Boolean;
   begin
      Assert (Czt_Replay.Within (SC.Sin, 1.0, L), "sin");
      Assert (Czt_Replay.Within (SC.Cos, 0.0, L), "cos");
      Assert
        (Czt_Replay.Within
           (Float_Help.To_F64 (FS.Sin),
            1.0,
            Czt_Replay.Limit
              (Czt_Replay.Czt_Factor,
               1,
               Float_Help.To_F64 (Float_Help.Epsilon),
               1.0)),
         "float sin");
      Assert (Float_Help.Epsilon = 2.0**(-23), "float epsilon");
      Assert (Long_Help.Epsilon = 2.0**(-52), "long epsilon");
      Assert
        (Long_Help.Round (2.5) = 3.0
         and then Long_Help.Round (-2.5) = -3.0
         and then Long_Help.Round (0.4) = 0.0,
         "round away from 0");
      Assert (Float_Help.Round (-0.5) = -1.0, "float round");
      Assert (Float_Help.From_F64 (16777217.0) = 16777216.0, "ties to even");
      Assert (Long_Help.Is_Finite (1.0e300), "finite");
      Czt_Fixture.Parse_Float ("inf", Inf, Ok);
      Czt_Fixture.Parse_Float ("nan", Nan, Ok);
      Assert (not Long_Help.Is_Finite (Inf), "inf");
      Assert (not Long_Help.Is_Finite (Nan), "nan");
   end Test_Helpers;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Czt");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Texts'Access, "error texts equal the Rust text");
      Register_Routine
        (T, Test_Constants'Access, "constants for both float types");
      Register_Routine
        (T, Test_Row_Counts'Access, "fixture row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "a bad row names the line");
      Register_Routine (T, Test_Floats'Access, "fixture float fields");
      Register_Routine
        (T, Test_Helpers'Access, "float helpers agree within tolerance");
      Register_Routine
        (T, Test_Direct_Replay'Access, "czt_direct replays the fixtures");
      Register_Routine (T, Test_Czt_Replay'Access, "czt replays the fixtures");
      Register_Routine
        (T, Test_Input_Rules'Access, "czt_direct and czt input rules");
      Register_Routine
        (T, Test_Agrees'Access, "czt agrees with czt_direct, n 1 to 70, 4096");
      Register_Routine
        (T, Test_Fft'Access, "fft equals the table-free fft in bits");
      Register_Routine
        (T, Test_Spiral'Access, "czt_spiral replays the fixtures and rules");
      Register_Routine
        (T, Test_Zoom'Access, "zoom_fft and band_frequencies replay");
      Register_Routine
        (T, Test_Extensions'Access, "frft, dtft_band and uncertainty rules");
   end Register_Tests;

end Czt_Tests;
