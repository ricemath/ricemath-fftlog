--  The Mellin transform on a logarithmic grid. This unit ports
--  src/mellin.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Transform;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
   with package Tr is new Ricemath_Fftlog.Transform (Real, Cx, Ops);
package Ricemath_Fftlog.Mellin with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The number of Complex scratch items of the Mellin procedures.
   --
   --  Formula: n plus the work length of the private Fourier transform.
   --  Units: items of Complex.
   --  Errors: the result is absent for N = 0 or when the size overflows.
   function Scratch_Len (N : Natural) return Tr.Length_Result;

   --  The signed index of the frequency of output M: M up to N / 2, then
   --  M - N. Rust: mellin::signed_index.
   function Signed_Index (M, N : Natural) return Long_Float;

   --  Cos and sin of Sign * pi * (M (N - 1) / N), reduced modulo 2 pi first.
   --  Rust: mellin::phase.
   function Phase (M, N, Sign : Long_Float) return Cx.Complex;

   --  Check the shared arguments of the Mellin procedures.
   --
   --  Errors: Invalid_Input named "dln" (not finite and positive) or "c"
   --  (not finite); Length named "scratch" when it has fewer than
   --  Scratch_Len (Samples) items; Overflow for a size that does not fit.
   --  Rust: mellin::prepare.
   procedure Prepare
     (Samples : Natural;
      Dln     : Real;
      C       : Real;
      Scratch : Cx.Complex_Array;
      Status  : out Outcome);

   --  Compute the Mellin transform of A on the line with real part C.
   --
   --  Formula: M(c + i t) = integral a(x) x^(c - 1) dx for x = exp (u), as
   --  the sum dln sum_j a_j exp (c u_j) exp (i t_m u_j), with
   --  u_j = (j - (n - 1) / 2) dln and t_m = 2 pi m / (n dln). Out_Buf (m) is
   --  in Fourier order: for m > n / 2 the index is m - n. Scratch needs
   --  Scratch_Len items. Extra items of Out_Buf stay unchanged.
   --  Units: A has the unit of the function; Dln and C have none.
   --  Errors: Invalid_Input named "a" (empty or not finite), "dln" or "c";
   --  Length named "out" or "scratch" when too short; Overflow for a weight
   --  exp (c u) or a result that does not fit. An error can leave Out_Buf
   --  changed.
   procedure Mellin
     (A       : Cx.Real_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Cx.Complex_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Undo Mellin, with the same grid and C as for the forward call.
   --
   --  Formula: the real part of the inverse Fourier sum, divided by
   --  n dln and weighted with exp (-c u_j). The imaginary part is rounding
   --  error for a real function.
   --  Units: as Mellin.
   --  Errors: those of Mellin; Invalid_Input named "m" when an input is not
   --  finite or M is empty.
   procedure Inverse_Mellin
     (M       : Cx.Complex_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

end Ricemath_Fftlog.Mellin;
