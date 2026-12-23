--  The setup and the checked example of docs/ada.md.

with Ricemath_Czt.Generic_Band;
with Ricemath_Czt.Generic_Direct;
with Ricemath_Czt.Generic_Fast;
with Ricemath_Czt.Generic_Float;
with Ricemath_Czt.Generic_Spiral;
with Ricemath_Czt.Generic_Types;
with Ricemath_Czt.Generic_Uncertainty;
with Ricemath_Czt.Generic_Zoom;

package Czt_Example is

   package Types is new Ricemath_Czt.Generic_Types (Long_Float);
   package Help is new Ricemath_Czt.Generic_Float (Long_Float);
   package Direct is new Ricemath_Czt.Generic_Direct (Long_Float, Types, Help);
   package Fast is new Ricemath_Czt.Generic_Fast (Long_Float, Types, Help);
   package Band is new
     Ricemath_Czt.Generic_Band (Long_Float, Types, Help, Fast);
   package Spiral is new Ricemath_Czt.Generic_Spiral (Long_Float, Types, Help);
   package Zoom is new
     Ricemath_Czt.Generic_Zoom (Long_Float, Types, Help, Fast);
   package Uncert is new
     Ricemath_Czt.Generic_Uncertainty
       (Long_Float,
        Types,
        Help,
        Fast,
        Band,
        Zoom);

   --  A number with four digits after the point.
   function Fmt (Value : Long_Float) return String;

   --  The text that the program prints: three results and one error.
   function Report return String;

end Czt_Example;
