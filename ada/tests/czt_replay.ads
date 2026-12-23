--  The replay helper: the comparison rules of the Rust replay
--  (tests/common/mod.rs, tests/direct.rs and tests/fast.rs). The tolerance
--  of a row is  Factor * (Length + 1) * Epsilon * Scale,  with the factor 8
--  for Direct and 16 for Czt.

with Czt_Fixture;

package Czt_Replay is

   Direct_Factor : constant Long_Float := 8.0;
   Czt_Factor    : constant Long_Float := 16.0;

   function Limit
     (Factor  : Long_Float;
      Length  : Natural;
      Epsilon : Long_Float;
      Scale   : Long_Float) return Long_Float;

   --  True when |Got - Expected| <= Limit. A NaN never passes.
   function Within (Got, Expected, Limit : Long_Float) return Boolean;

   --  The items of a list with commas; empty items are skipped.
   function List (Text : String) return Czt_Fixture.Field_Vectors.Vector;

   --  The rows of one function (the first column). Raises Fixture_Error
   --  when there is no row.
   function Rows
     (T : Czt_Fixture.Table; Function_Name : String)
      return Czt_Fixture.Row_Vectors.Vector;

end Czt_Replay;
