with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Czt_Fixture is

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Inf_Bits : constant Interfaces.Unsigned_64 := 16#7FF0_0000_0000_0000#;
   Nan_Bits : constant Interfaces.Unsigned_64 := 16#7FF8_0000_0000_0000#;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Is_Nan (X : Long_Float) return Boolean
   is (not (X <= 0.0) and then not (X > 0.0));

   function Is_Inf (X : Long_Float) return Boolean
   is (X > Long_Float'Last or else X < -Long_Float'Last);

   function Split
     (Text : String; Separator : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   --  Adds one line to the table; Number is the line number for errors.
   procedure Add_Line
     (Result : in out Table; Path : String; Number : Natural; Line : String) is
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      declare
         Fields : constant Field_Vectors.Vector := Split (Line, ASCII.HT);
      begin
         if Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Natural (Fields.Length) /= Natural (Result.Columns.Length) then
            raise Fixture_Error
              with
                Path
                & ":"
                & Image (Number)
                & ": "
                & Image (Natural (Fields.Length))
                & " fields, expected "
                & Image (Natural (Result.Columns.Length));
         else
            Result.Rows.Append (Fields);
         end if;
      end;
   end Add_Line;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw'Last - 1
               else Raw'Last);
         begin
            Add_Line (Result, Path, Number, Raw (Raw'First .. Last));
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (Row : Field_Vectors.Vector; Index : Positive) return String
   is (To_String (Row (Index)));

   function Count (T : Table; Name : String) return Natural is
      Total : Natural := 0;
   begin
      for Row of T.Rows loop
         if To_String (Row (1)) = Name then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count;

   procedure Parse_Float
     (Text : String; Value : out Long_Float; Ok : out Boolean) is
   begin
      Ok := True;
      Value := 0.0;
      if Text = "-" then
         Ok := False;
      elsif Text = "nan" then
         Value := To_Float (Nan_Bits);
      elsif Text = "inf" then
         Value := To_Float (Inf_Bits);
      elsif Text = "-inf" then
         Value := -To_Float (Inf_Bits);
      else
         Value := Long_Float'Value (Text);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Text & """";
   end Parse_Float;

end Czt_Fixture;
