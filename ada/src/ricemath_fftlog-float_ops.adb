with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fftlog.Float_Ops
  with SPARK_Mode => Off
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;
      end if;
      return Fn.Arctan (Y, X);
   end Atan2;

   function Cos (X : Real) return Real
   is (Fn.Cos (X));

   function Epsilon return Real
   is (Real'Model_Epsilon);

   function Exp (X : Real) return Real
   is (Fn.Exp (X));

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function Hypot (X, Y : Real) return Real is
      A     : constant Real := abs X;
      B     : constant Real := abs Y;
      Big   : constant Real := Real'Max (A, B);
      Small : constant Real := Real'Min (A, B);
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      declare
         R : constant Real := Small / Big;
      begin
         return Big * Fn.Sqrt (1.0 + R * R);
      end;
   end Hypot;

   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Ln (X : Real) return Real
   is (Fn.Log (X));

   --  Veltkamp split and Dekker product: exact when no step overflows.
   function Product_Error (X, Y, P : Real) return Real is
      Factor : constant Real := 2.0**((Real'Machine_Mantissa + 1) / 2) + 1.0;
      Cx     : constant Real := Factor * X;
      X_Hi   : constant Real := Cx - (Cx - X);
      X_Lo   : constant Real := X - X_Hi;
      Cy     : constant Real := Factor * Y;
      Y_Hi   : constant Real := Cy - (Cy - Y);
      Y_Lo   : constant Real := Y - Y_Hi;
   begin
      return ((X_Hi * Y_Hi - P) + X_Hi * Y_Lo + X_Lo * Y_Hi) + X_Lo * Y_Lo;
   end Product_Error;

   function Remainder (X, Y : Real) return Real
   is (Real'Remainder (X, Y));

   function Sin (X : Real) return Real
   is (Fn.Sin (X));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

end Ricemath_Fftlog.Float_Ops;
