--  FFTLog coefficients and the offset that makes the Nyquist coefficient
--  real. This unit ports src/coefficient.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
package Ricemath_Fftlog.Coefficient with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  Fill the first n / 2 + 1 items of Out_Buf with the FFTLog coefficients.
   --
   --  Formula: for y = 2 pi m / (n dln), each item is
   --  2^(bias + i y) gamma ((mu + 1 + bias + i y) / 2) divided by
   --  gamma ((mu + 1 - bias - i y) / 2), times exp (-i y offset). The
   --  gamma ratio uses Ln_Gamma. The work is in Long_Float, then rounded
   --  once to Real. Extra items of Out_Buf stay unchanged.
   --  Units: Dln and Offset are logarithms (no unit); Mu and Bias have none.
   --  Errors: Invalid_Input named "mu" or "offset" when not finite; "bias"
   --  when a gamma real part is outside (0, 1e6]; "n" when it is 0; "dln"
   --  when it is not finite and positive or a gamma imaginary part is above
   --  1e6. Length named "out" when Out_Buf has fewer than n / 2 + 1 items;
   --  these leave Out_Buf unchanged. Overflow named "coefficients" when an
   --  item does not fit in Real; earlier items can then have been written.
   procedure Coefficients
     (Mu      : Real;
      Bias    : Real;
      N       : Natural;
      Dln     : Real;
      Offset  : Real;
      Out_Buf : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Give the low-ringing offset nearest to Initial.
   --
   --  Formula: at y = pi / dln, choose offset so that
   --  Im (log U (bias + i y)) - y offset is an integer multiple of pi. Valid
   --  offsets are spaced by dln. The result is initial +
   --  remainder (base - initial, dln), with base = Im (log U) / y.
   --  Units: Dln, Initial and the result are logarithms (no unit).
   --  Errors: Invalid_Input named "mu" when not finite; "bias" when a gamma
   --  real part is outside (0, 1e6]; "dln" when not finite and positive or
   --  pi / (2 dln) is above 1e6; "initial" when it or initial / dln is not
   --  finite. Overflow named "low_ringing_offset" when the result does not
   --  fit in Real.
   procedure Low_Ringing_Offset
     (Mu      : Real;
      Bias    : Real;
      Dln     : Real;
      Initial : Real;
      Value   : in out Real;
      Status  : out Outcome);

end Ricemath_Fftlog.Coefficient;
