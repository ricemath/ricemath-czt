with Ada.Strings.Unbounded;

package body Czt_Replay is

   use Czt_Fixture;

   function Limit
     (Factor  : Long_Float;
      Length  : Natural;
      Epsilon : Long_Float;
      Scale   : Long_Float) return Long_Float
   is (Factor * (Long_Float (Length) + 1.0) * Epsilon * Scale);

   function Within (Got, Expected, Limit : Long_Float) return Boolean
   is (abs (Got - Expected) <= Limit);

   function List (Text : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
   begin
      for Part of Split (Text, ',') loop
         if Ada.Strings.Unbounded.Length (Part) > 0 then
            Result.Append (Part);
         end if;
      end loop;
      return Result;
   end List;

   function Rows
     (T : Table; Function_Name : String) return Row_Vectors.Vector
   is
      Result : Row_Vectors.Vector;
   begin
      for Row of T.Rows loop
         if Field (Row, 1) = Function_Name then
            Result.Append (Row);
         end if;
      end loop;
      if Result.Is_Empty then
         raise Fixture_Error with "no fixture rows for " & Function_Name;
      end if;
      return Result;
   end Rows;

end Czt_Replay;
