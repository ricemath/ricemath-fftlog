--  The spherical Bessel transform on a logarithmic grid. This unit ports
--  src/spherical.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Transform;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
   with package Tr is new Ricemath_Fftlog.Transform (Real, Cx, Ops);
package Ricemath_Fftlog.Spherical with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The weight exponent shift of the relation to J: the input carries
   --  r^(-1/2). Rust: spherical::shape, first item.
   Tilt : constant Long_Float := 0.5;

   --  The log of the constant of the relation to J: ln (pi / 2) / 2, so the
   --  output carries sqrt (pi / 2) k^(-1/2). Rust: spherical::shape, second
   --  item.
   function Log_Scale return Long_Float;

   --  The order of the Bessel function that the relation uses, L + 1/2,
   --  added in Long_Float and rounded once to Real. Rust: spherical::order.
   function Order (L : Real) return Real;

   --  Compute a Hankel-type transform with a spherical kernel.
   --
   --  Formula: A(k) = k integral a(r) j_l(k r) dr, the rule of Tr.Fht with
   --  the kernel j_l. The grid is r_j = exp (x_j) and k_j = exp (x_j + offset)
   --  with x_j = (j - (n - 1) / 2) dln. The bias weights are those of Fht
   --  for the order l + 1/2; the factor r^(-1/2) of
   --  j_l(x) = sqrt (pi / (2 x)) J_(l+1/2)(x) is applied on the input and
   --  sqrt (pi / 2) k^(-1/2) on the output. For a(r) = r^(l+2) exp (-r^2 / 2)
   --  the exact result is sqrt (pi / 2) k^(l+1) exp (-k^2 / 2).
   --  Units: as Tr.Fht; L, Dln, Offset and Bias have none.
   --  Errors: those of Tr.Fht with L + 1/2 as the order mu.
   procedure Spherical_Bessel
     (A       : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Undo Spherical_Bessel, with the same grid and bias.
   --
   --  Formula: as Tr.Ifht for the order l + 1/2, with the factors of
   --  Spherical_Bessel reversed.
   --  Units: as Spherical_Bessel.
   --  Errors: those of Tr.Ifht with L + 1/2 as the order mu.
   procedure Ispherical_Bessel
     (A       : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

end Ricemath_Fftlog.Spherical;
