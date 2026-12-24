with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Czt_Doc_Tests;
with Czt_Tests;

procedure Test_Runner is
   use type AUnit.Status;

   Cases  : aliased Czt_Tests.Test_Case;
   Docs   : aliased Czt_Doc_Tests.Test_Case;
   Result : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Result.Add_Test (Cases'Access);
      Result.Add_Test (Docs'Access);
      return Result'Unrestricted_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
