with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Czt;

package body Czt_Example is

   use Ricemath_Czt;

   function Fmt (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fmt;

   function Report return String is
      LF     : constant Character := Ada.Characters.Latin_1.LF;
      Text   : String (1 .. 600);
      Last   : Natural := 0;
      Signal : constant Types.Complex_Array (0 .. 1) :=
        [(Re => 1.0, Im => 0.0), (Re => -1.0, Im => 0.0)];
      Spec   : Types.Complex_Array (0 .. 3) := [others => Types.Zero];
      Freqs  : Types.Real_Array (0 .. 4) := [others => 0.0];
      Empty  : constant Types.Complex_Array (0 .. -1) := [];
      Result : Outcome;

      procedure Add (Line : String) is
      begin
         Text (Last + 1 .. Last + Line'Length + 1) := Line & LF;
         Last := Last + Line'Length + 1;
      end Add;
   begin
      Result := Direct.Czt_Direct (Signal, 0.0, 0.0625, Spec);
      if Result.Ok then
         for K in Spec'Range loop
            Add
              ("out("
               & Ada.Strings.Fixed.Trim (Integer'Image (K), Ada.Strings.Left)
               & ") = "
               & Fmt (Spec (K).Re)
               & " "
               & Fmt (Spec (K).Im));
         end loop;
      end if;
      Result := Zoom.Band_Frequencies (0.0, 100.0, True, Freqs);
      if Result.Ok then
         Add ("last frequency = " & Fmt (Freqs (Freqs'Last)));
      end if;
      Result := Direct.Czt_Direct (Empty, 0.0, 0.0625, Spec);
      if not Result.Ok then
         Add ("error: " & Message (Result.Failure));
      end if;
      return Text (1 .. Last);
   end Report;

end Czt_Example;
