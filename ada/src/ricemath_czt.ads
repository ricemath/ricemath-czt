--  The Ada port of the ricemath-czt crate. An error is a value, not an exception.

package Ricemath_Czt
  with SPARK_Mode => On
is

   Version : constant String := "0.0.0";

   Max_Name_Length   : constant := 64;
   Max_Reason_Length : constant := 128;

   --  A short text of fixed capacity, for the names and reasons in errors.
   type Text (Capacity : Positive) is private;

   function Make (Source : String; Capacity : Positive) return Text;
   function Image (Item : Text) return String;

   type Error_Kind is (Invalid_Input, Length, Overflow, Write);

   --  One variant for each variant of the Rust Error enum.
   type Error (Kind : Error_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name   : Text (Max_Name_Length);
            Input_Reason : Text (Max_Reason_Length);

         when Length =>
            Length_Name : Text (Max_Name_Length);
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text (Max_Name_Length);

         when Write =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error;
   function Length_Error
     (Name : String; Expected, Found : Natural) return Error;
   function Overflow_Error (Function_Name : String) return Error;
   function Write_Error return Error;

   --  The result of a function that returns no value: Ok, or an error.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   Success : constant Outcome := (Ok => True);

   function Failed (E : Error) return Outcome
   is (Ok => False, Failure => E);

   --  The text of the Rust Display of the error.
   function Message (E : Error) return String;

private

   type Text (Capacity : Positive) is record
      Used : Natural := 0;
      Data : String (1 .. Capacity) := [others => ' '];
   end record;

end Ricemath_Czt;
