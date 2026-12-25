--  The float helpers of the Rust Float trait: epsilon, conversion from and
--  to Long_Float, the finite test, ln, atan2 and hypot. The math functions
--  come from Ada.Numerics.Generic_Elementary_Functions.

generic
   type Real is digits <>;
package Ricemath_Fftlog.Float_Ops with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The machine epsilon: 2**(-23) or 2**(-52).
   function Epsilon return Real;

   --  The value nearest to V.
   function From_F64 (V : Long_Float) return Real;

   --  The value as Long_Float.
   function To_F64 (X : Real) return Long_Float;

   --  True when X is neither infinite nor NaN.
   function Is_Finite (X : Real) return Boolean;

   --  The natural logarithm. X must be above 0.
   function Ln (X : Real) return Real;

   --  The exponential, cosine and sine.
   function Exp (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Sin (X : Real) return Real;

   --  The IEEE remainder of X by Y, as libm remainder.
   function Remainder (X, Y : Real) return Real;

   --  The exact error of the product: X * Y - P, where P is the rounded
   --  product X * Y. It replaces the fused multiply-add of the Rust grid.
   function Product_Error (X, Y, P : Real) return Real;

   --  The angle of the point (X, Y).
   function Atan2 (Y, X : Real) return Real;

   --  The square root of X * X + Y * Y, without overflow of the square.
   function Hypot (X, Y : Real) return Real;

end Ricemath_Fftlog.Float_Ops;
