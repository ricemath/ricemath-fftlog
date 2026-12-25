--  Forward and inverse logarithmic Hankel transforms. This unit ports
--  src/transform.rs and the private Fourier transforms of src/fft.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
package Ricemath_Fftlog.Transform with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The Rust Option<usize>. The size type is Natural, so a size above
   --  Natural'Last is "absent" here, where Rust has usize::MAX.
   type Length_Result (Present : Boolean := False) is record
      case Present is
         when True =>
            Count : Natural;

         when False =>
            null;
      end case;
   end record;

   --  The number of Complex scratch items for a transform of length N.
   --
   --  Formula: radix two needs n + n / 2 + 1 items. Other lengths also need
   --  twice the smallest power of two that is at least 2 n - 1, for the
   --  Bluestein convolution.
   --  Units: items of Complex.
   --  Errors: the result is absent for N = 0 or when the size overflows.
   function Fht_Scratch_Len (N : Natural) return Length_Result;

   --  The work length of the private Fourier transform of length N: 0 for
   --  radix two, else twice the smallest power of two that is at least
   --  2 n - 1. Absent for N = 0 or on overflow. Rust: fft::work_len.
   function Work_Length (N : Natural) return Length_Result;

   --  The Fourier transform of Data for any nonzero length. An inverse one
   --  includes the division by the length. Work needs Work_Length items.
   --  Ok is False when a value does not fit. Rust: fft::transform.
   procedure Transform
     (Data    : in out Cx.Complex_Array;
      Work    : in out Cx.Complex_Array;
      Inverse : Boolean;
      Ok      : out Boolean);

   --  A named input error. Rust: transform::invalid.
   function Invalid (Name, Reason : String) return Outcome;

   --  A slice length check. Rust: transform::length.
   function Length_Check
     (Name : String; Found, Expected : Natural) return Outcome;

   --  The overflow error of the transforms, named "fht/ifht".
   function Overflow return Outcome;

   --  The weight exp (Exponent) applied to Value in Long_Float, rounded once
   --  to Real. Invalid_Input named "bias" for a weight that is not finite;
   --  Overflow when the result does not fit. Rust: transform::weighted.
   procedure Weighted
     (Value    : Real;
      Exponent : Long_Float;
      Result   : out Real;
      Status   : out Outcome);

   --  The shared transform, with the parameters in the order mu, dln,
   --  offset, bias. Tilt and Log_Scale are the shape of the weights. Other
   --  rows of the crate (Mellin, spherical) call it.
   --  Errors: see Fht. Errors leave Out_Buf unchanged.
   procedure Run
     (A         : Cx.Real_Array;
      Mu        : Real;
      Dln       : Real;
      Offset    : Real;
      Bias      : Real;
      Tilt      : Long_Float;
      Log_Scale : Long_Float;
      Out_Buf   : in out Cx.Real_Array;
      Scratch   : in out Cx.Complex_Array;
      Inverse   : Boolean;
      Status    : out Outcome);

   --  Compute the Hankel transform of A on a logarithmic grid, for all k.
   --
   --  Formula: A(k) = k integral a(r) J_mu(k r) dr (the scipy.fft.fht
   --  convention). The grid centers obey k_c r_c = exp (offset), and the
   --  spacing is dln for both grids. The input is weighted with
   --  exp (-bias x) and the output with exp (-bias (x + offset)), where
   --  x = (j - (n - 1) / 2) dln. For an even n, only the real part of the
   --  Nyquist coefficient is used.
   --  Units: A has the unit of the function; dln, offset, bias and mu have
   --  none. Extra items of Out_Buf and Scratch stay unchanged.
   --  Errors: Invalid_Input named "a" when A is empty or not finite, or the
   --  name of a bad parameter as in Coefficients; "bias" when a weight is not
   --  finite. Length named "out" or "scratch" when shorter than A'Length or
   --  Fht_Scratch_Len. Overflow named "fht/ifht" for a size, coefficient or
   --  result that does not fit.
   procedure Fht
     (A       : Cx.Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Undo Fht: go from the transformed values back to the samples.
   --
   --  Formula: reverse the bias weights, divide by the Fourier coefficients
   --  and apply the inverse Fourier normalization. The real Nyquist
   --  coefficient is used for an even n.
   --  Units: as Fht. Extra items of Out_Buf and Scratch stay unchanged.
   --  Errors: those of Fht. A zero coefficient gives Invalid_Input named
   --  "offset".
   procedure Ifht
     (A       : Cx.Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

end Ricemath_Fftlog.Transform;
