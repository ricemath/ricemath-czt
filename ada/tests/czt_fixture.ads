--  The reader of the tab separated files of tests/fixtures/.
--  A line that starts with # is a comment. The first other line holds the
--  column names. A field "-" means no value; "nan", "inf" and "-inf" are
--  the special floats; a field can be empty.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Czt_Fixture is

   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Raised for a bad row; the message is "path:line: text".
   Fixture_Error : exception;

   function Read (Path : String) return Table;

   --  The index of a column, or 0.
   function Column (T : Table; Name : String) return Natural;

   --  The text of a field of a row.
   function Field (Row : Field_Vectors.Vector; Index : Positive) return String;

   --  The number of rows whose first column is Name.
   function Count (T : Table; Name : String) return Natural;

   function Split
     (Text : String; Separator : Character) return Field_Vectors.Vector;

   --  The number of a field. Ok is False for "-". Raises Fixture_Error
   --  for a bad number.
   procedure Parse_Float
     (Text : String; Value : out Long_Float; Ok : out Boolean);

   function Is_Nan (X : Long_Float) return Boolean;

   function Is_Inf (X : Long_Float) return Boolean;

end Czt_Fixture;
