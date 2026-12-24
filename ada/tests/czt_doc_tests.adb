with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Czt_Example;

package body Czt_Doc_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   type Name_List is array (Positive range <>) of Unbounded_String;

   function "+" (Source : String) return Unbounded_String
   renames To_Unbounded_String;

   Doc_Path   : constant String := "docs/ada.md";
   Alire_Path : constant String := "ada/alire.toml";
   Code_Path  : constant String := "ada/examples/czt_example.adb";

   --  The public subprograms of the generic packages: each has a section.
   Documented : constant Name_List :=
     [+"Czt_Direct",
      +"Czt_Scratch_Len",
      +"Czt",
      +"Czt_Batch",
      +"Czt_Spiral",
      +"Band_Frequencies",
      +"Zoom_Fft",
      +"Frft",
      +"Frft_Inverse",
      +"Dtft_Band",
      +"Dtft_Band_Real",
      +"Czt_U",
      +"Frft_U",
      +"Dtft_Band_U",
      +"Dtft_Band_Real_U",
      +"Zoom_Fft_U",
      +"Amplitude_Phase_U"];

   --  Internal helpers in the specs: they are not part of the user page.
   Helpers : constant Name_List := [+"Fft", +"Intervals", +"Count"];

   Spec_Files : constant Name_List :=
     [+"ada/src/ricemath_czt-generic_direct.ads",
      +"ada/src/ricemath_czt-generic_fast.ads",
      +"ada/src/ricemath_czt-generic_band.ads",
      +"ada/src/ricemath_czt-generic_spiral.ads",
      +"ada/src/ricemath_czt-generic_zoom.ads",
      +"ada/src/ricemath_czt-generic_uncertainty.ads"];

   --  What each section of a function must have.
   Section_Keys : constant Name_List :=
     [+"**In plain words:**",
      +"**Call:**",
      +"**Inputs:**",
      +"**Result:**",
      +"**Errors:**",
      +"**Example:**",
      +"**Method:**"];

   Alire_Keys : constant Name_List :=
     [+"description = ",
      +"long-description = ",
      +"website = ",
      +"authors = ",
      +"maintainers = ",
      +"maintainers-logins = ",
      +"licenses = ",
      +"tags = "];

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   --  The index of the first line that equals Text, or 0.
   function Find (Doc : Lines; Text : String) return Natural is
   begin
      for I in Doc.First_Index .. Doc.Last_Index loop
         if Doc (I) = Text then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   --  True when a line of From .. To starts with Prefix.
   function Has
     (Doc : Lines; From, To : Natural; Prefix : String) return Boolean is
   begin
      for I in From .. To loop
         if Starts (Doc (I), Prefix) then
            return True;
         end if;
      end loop;
      return False;
   end Has;

   --  The last line of the section that starts at From.
   function Section_End (Doc : Lines; From : Positive) return Positive is
   begin
      for I in From + 1 .. Doc.Last_Index loop
         if Starts (Doc (I), "## ") or else Starts (Doc (I), "### ") then
            return I - 1;
         end if;
      end loop;
      return Doc.Last_Index;
   end Section_End;

   --  The lines of the fenced block that follows the marker line. First is
   --  the number of the first line of the block, or 0 if there is no block.
   procedure Block
     (Doc : Lines; Marker : String; Item : out Lines; First : out Natural)
   is
      Mark : constant Natural := Find (Doc, Marker);
   begin
      Item.Clear;
      First := 0;
      if Mark = 0 or else Mark + 2 > Doc.Last_Index then
         return;
      end if;
      First := Mark + 2;
      for I in First .. Doc.Last_Index loop
         exit when Starts (Doc (I), "```");
         Item.Append (Doc (I));
      end loop;
   end Block;

   function Listed (Name : String) return Boolean is
   begin
      for Item of Documented loop
         if To_String (Item) = Name then
            return True;
         end if;
      end loop;
      for Item of Helpers loop
         if To_String (Item) = Name then
            return True;
         end if;
      end loop;
      return False;
   end Listed;

   --  The name after "   function " or "   procedure ", or "".
   function Subprogram_Name (Line : String) return String is
      Offset : Natural := 0;
   begin
      if Starts (Line, "   function ") then
         Offset := 12;
      elsif Starts (Line, "   procedure ") then
         Offset := 13;
      else
         return "";
      end if;
      declare
         Rest : constant String := Line (Line'First + Offset .. Line'Last);
         Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
      begin
         return (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
      end;
   end Subprogram_Name;

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read_Lines (Doc_Path);
   begin
      for Item of Documented loop
         declare
            Name  : constant String := To_String (Item);
            First : constant Natural := Find (Doc, "### " & Name);
         begin
            Assert (First /= 0, "docs/ada.md has no section for " & Name);
            for Key of Section_Keys loop
               Assert
                 (Has (Doc, First, Section_End (Doc, First), To_String (Key)),
                  "docs/ada.md: section "
                  & Name
                  & " has no "
                  & To_String (Key));
            end loop;
         end;
      end loop;
   end Test_Functions;

   procedure Test_Specs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Path of Spec_Files loop
         for Line of Read_Lines (To_String (Path)) loop
            declare
               Name : constant String := Subprogram_Name (Line);
            begin
               Assert
                 (Name = "" or else Listed (Name),
                  To_String (Path) & ": " & Name & " is not in docs/ada.md");
            end;
         end loop;
      end loop;
   end Test_Specs;

   --  The code block of the page equals the body of Report in the file.
   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Lines := Read_Lines (Doc_Path);
      Code  : constant Lines := Read_Lines (Code_Path);
      Item  : Lines;
      First : Natural;
      Start : constant Natural :=
        Find (Code, "   function Report return String is");
      Count : Natural := 0;
   begin
      Block
        (Doc, "<!-- code of ada/examples/czt_example.adb -->", Item, First);
      Assert (First /= 0 and then Start /= 0, "no example code block");
      for Line of Item loop
         Assert
           (Start + Count <= Code.Last_Index
            and then Code (Start + Count) = Line,
            "docs/ada.md:"
            & Natural'Image (First + Count)
            & ": the code differs from "
            & Code_Path
            & ": "
            & Line);
         Count := Count + 1;
      end loop;
      Assert
        (Code (Start + Count - 1) = "   end Report;",
         "docs/ada.md: the code block ends before the end of Report");
   end Test_Example_Code;

   --  The output block of the page equals the text that Report returns.
   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      LF    : constant String := [1 => Ada.Characters.Latin_1.LF];
      Doc   : constant Lines := Read_Lines (Doc_Path);
      Text  : constant String := Czt_Example.Report;
      Item  : Lines;
      First : Natural;
      Count : Natural := 0;
      From  : Positive := Text'First;
   begin
      Block
        (Doc,
         "<!-- expected output of ada/examples/czt_example.adb -->",
         Item,
         First);
      Assert (First /= 0, "no example output block");
      for Line of Item loop
         declare
            Stop : constant Natural :=
              Ada.Strings.Fixed.Index (Text, LF, From);
         begin
            Assert
              (Stop /= 0 and then Text (From .. Stop - 1) = Line,
               "docs/ada.md:"
               & Natural'Image (First + Count)
               & ": the output line differs from the program: "
               & Line);
            From := Stop + 1;
            Count := Count + 1;
         end;
      end loop;
      Assert (From = Text'Last + 1, "the program prints more than the page");
   end Test_Example_Output;

   --  The text between the first and the last quote of a line.
   function Quoted (Line : String) return String is
      First : constant Natural := Ada.Strings.Fixed.Index (Line, """");
      Last  : constant Natural :=
        Ada.Strings.Fixed.Index (Line, """", Ada.Strings.Backward);
   begin
      if First = 0 or else Last <= First then
         return "";
      end if;
      return Line (First + 1 .. Last - 1);
   end Quoted;

   --  Each quoted text of the line is at most 15 characters.
   procedure Check_Tags (Line : String) is
      Start : Natural := 0;
   begin
      for I in Line'Range loop
         if Line (I) = '"' then
            if Start = 0 then
               Start := I;
            else
               Assert (I - Start - 1 in 1 .. 15, "a tag is too long");
               Start := 0;
            end if;
         end if;
      end loop;
   end Check_Tags;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : constant Lines := Read_Lines (Alire_Path);
   begin
      for Key of Alire_Keys loop
         Assert
           (Has (File, File.First_Index, File.Last_Index, To_String (Key)),
            "ada/alire.toml has no field " & To_String (Key));
      end loop;
      for Line of File loop
         if Starts (Line, "description = ") then
            Assert
              (Quoted (Line)'Length in 1 .. 72, "the description is too long");
         elsif Starts (Line, "maintainers = ") then
            Assert
              (Line = "maintainers = [""Kevin J. Rice <info@ricemath.com>""]",
               "maintainers differs from the owner decision");
         elsif Starts (Line, "tags = ") then
            Check_Tags (Line);
         end if;
      end loop;
      Assert
        (Find (File, "See https://ricemath.com/czt") /= 0,
         "the long description has no link");
   end Test_Alire;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Czt documents");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Functions'Access, "every public function has a section");
      Register_Routine
        (T,
         Test_Specs'Access,
         "every public subprogram of the specs is listed");
      Register_Routine
        (T, Test_Example_Code'Access, "the example code equals the page");
      Register_Routine
        (T, Test_Example_Output'Access, "the example output equals the page");
      Register_Routine
        (T, Test_Alire'Access, "alire.toml has the fields of the index");
   end Register_Tests;

end Czt_Doc_Tests;
