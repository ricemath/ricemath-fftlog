with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fftlog.Float_Ops
  with SPARK_Mode => Off
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real
   is (Real'Model_Epsilon);

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Ln (X : Real) return Real
   is (Fn.Log (X));

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;
      end if;
      return Fn.Arctan (Y, X);
   end Atan2;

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

end Ricemath_Fftlog.Float_Ops;
