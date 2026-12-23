with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Czt;
with Ricemath_Czt.Generic_Types;

package body Czt_Tests is

   use AUnit.Assertions;
   use Ricemath_Czt;

   package Float_Types is new Ricemath_Czt.Generic_Types (Float);
   package Long_Types is new Ricemath_Czt.Generic_Types (Long_Float);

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
   end Register_Tests;

end Czt_Tests;
