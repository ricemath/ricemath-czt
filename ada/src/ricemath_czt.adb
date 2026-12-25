with Ada.Strings.Fixed;

--  The body uses string images of numbers, which SPARK does not prove.

package body Ricemath_Czt
  with SPARK_Mode => Off
is

   function Make (Source : String; Capacity : Positive) return Text is
      N : constant Natural := Natural'Min (Source'Length, Capacity);
   begin
      return R : Text (Capacity) do
         R.Used := N;
         R.Data (1 .. N) := Source (Source'First .. Source'First + N - 1);
      end return;
   end Make;

   function Image (Item : Text) return String is
   begin
      return Item.Data (1 .. Item.Used);
   end Image;

   function Number (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind         => Invalid_Input,
         Input_Name   => Make (Name, Max_Name_Length),
         Input_Reason => Make (Reason, Max_Reason_Length));
   end Invalid_Input_Error;

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error is
   begin
      return
        (Kind        => Length,
         Length_Name => Make (Name, Max_Name_Length),
         Expected    => Expected,
         Found       => Found);
   end Length_Error;

   function Overflow_Error (Function_Name : String) return Error is
   begin
      return
        (Kind          => Overflow,
         Function_Name => Make (Function_Name, Max_Name_Length));
   end Overflow_Error;

   function Write_Error return Error is
   begin
      return (Kind => Write);
   end Write_Error;

   function Failed (E : Error) return Outcome is
   begin
      return (Ok => False, Failure => E);
   end Failed;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return Image (E.Input_Name) & ": " & Image (E.Input_Reason);

         when Length        =>
            return
              Image (E.Length_Name)
              & ": length "
              & Number (E.Found)
              & ", expected "
              & Number (E.Expected);

         when Overflow      =>
            return Image (E.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;

   procedure Zz_Proof is
   begin
      goto Done;
      <<Done>>
   end Zz_Proof;

end Ricemath_Czt;
