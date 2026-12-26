--  The logarithm of the gamma function of a complex number in the right
--  half-plane. This unit ports src/gamma.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
package Ricemath_Fftlog.Gamma with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The logarithm of the gamma function of Z.
   --
   --  Formula: ln gamma(z) = ln gamma(z + 1) - ln z until |z| >= 10, then
   --  Stirling's series with the terms B(2k) / (2k (2k - 1)), k = 1 to 7.
   --  Units: none; Z and Value are pure numbers. The imaginary part of Value
   --  is the continuous one: it is 0 on the real axis.
   --  Errors: Invalid_Input named "z" when the real part is not above 0, or a
   --  part is above 1e6 in size or is not a number. Value is then unchanged.
   procedure Ln_Gamma
     (Z : Cx.Complex; Value : in out Cx.Complex; Status : out Outcome);

end Ricemath_Fftlog.Gamma;
