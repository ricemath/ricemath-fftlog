--  The complex number of the crate: two floats, real part first.

generic
   type Real is digits <>;
package Ricemath_Fftlog.Complex_Types with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   type Complex is record
      Re : Real;
      Im : Real;
   end record;

   Zero : constant Complex := (Re => 0.0, Im => 0.0);

   function New_Complex (Re, Im : Real) return Complex
   is (Re => Re, Im => Im);

end Ricemath_Fftlog.Complex_Types;
