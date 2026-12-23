--  The tests that keep docs/ada.md and ada/alire.toml right: each public
--  function has a section, the example code and output equal the files of
--  ada/examples/, and the fields of the Alire index are there.

with AUnit.Test_Cases;

package Czt_Doc_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Test_Case);

end Czt_Doc_Tests;
