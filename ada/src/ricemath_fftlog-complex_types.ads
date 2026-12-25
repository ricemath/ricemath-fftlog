--  The complex number of the crate: two floats, real part first.

generic
   type Real is digits <>;
package Ricemath_Fftlog.Complex_Types with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   type Complex is record
      Re : Real;
      Im : Real;
   end record;

   type Real_Array is array (Positive range <>) of Real;

   type Complex_Array is array (Positive range <>) of Complex;

   Zero : constant Complex := (Re => 0.0, Im => 0.0);

   --  The sum, as in src/complex.rs.
   function "+" (A, B : Complex) return Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   --  The difference, as in src/complex.rs.
   function "-" (A, B : Complex) return Complex
   is (Re => A.Re - B.Re, Im => A.Im - B.Im);

   --  The product, with the operations and the order of src/complex.rs.
   function "*" (A, B : Complex) return Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function New_Complex (Re, Im : Real) return Complex
   is (Re => Re, Im => Im);

end Ricemath_Fftlog.Complex_Types;
