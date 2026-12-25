--  The uncertainty of the transforms: exact variances of linear maps. This
--  unit ports src/uncertainty.rs.
--
--  Each sample has an independent standard uncertainty. Each transform is
--  linear, y = A x, so var (y_k) = sum_j (A_kj std_dev_j)^2 exactly. The
--  kernel of the logarithmic transforms depends only on the difference of
--  the grid positions, so the sum is one circular convolution with the
--  squared kernel.

with Ricemath_Fftlog.Coefficient;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Mellin;
with Ricemath_Fftlog.Spherical;
with Ricemath_Fftlog.Transform;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
   with package Tr is new Ricemath_Fftlog.Transform (Real, Cx, Ops);
   with package Coef is new Ricemath_Fftlog.Coefficient (Real, Cx, Ops);
   with package Mel is new Ricemath_Fftlog.Mellin (Real, Cx, Ops, Tr);
   with package Sph is new Ricemath_Fftlog.Spherical (Real, Cx, Ops, Tr);
package Ricemath_Fftlog.Uncertainty with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The variances of one Mellin value: of the real part, of the imaginary
   --  part, and their covariance. Rust: [T; 3].
   type Variance is record
      Var_Re : Real;
      Var_Im : Real;
      Cov    : Real;
   end record;

   type Variance_Array is array (Positive range <>) of Variance;

   --  The number of Complex scratch items of the procedures with an
   --  uncertainty, except Mellin_U.
   --
   --  Formula: 2 n plus the work length of the private Fourier transform.
   --  Units: items of Complex.
   --  Errors: the result is absent for N = 0 or when the size overflows.
   function Fht_U_Scratch_Len (N : Natural) return Tr.Length_Result;

   --  Compute Fht and the standard uncertainty of each output.
   --
   --  Formula: var (y_k) = sum_j (A_kj std_dev_j)^2, as one circular
   --  convolution of the squared sample variances with the squared kernel.
   --  Units: Out_Std has the unit of Out_Buf; Std_Dev has the unit of A. One
   --  item in Std_Dev is used for all samples.
   --  Errors: those of Tr.Fht; Invalid_Input named "std_dev" for a value
   --  that is not finite or is negative; Length named "std_dev" unless it
   --  has 1 or A'Length items, and "out", "out_std" or "scratch" when short
   --  (Fht_U_Scratch_Len items).
   procedure Fht_U
     (A       : Cx.Real_Array;
      Std_Dev : Cx.Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Out_Std : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Compute Ifht and the standard uncertainty of each output.
   --  Formula, units and errors: as Fht_U, for the inverse transform.
   procedure Ifht_U
     (A       : Cx.Real_Array;
      Std_Dev : Cx.Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Out_Std : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Compute Spherical_Bessel and the standard uncertainty of each output.
   --  Formula, units and errors: as Fht_U, with the order L + 1/2 and the
   --  weights of the spherical transform.
   procedure Spherical_Bessel_U
     (A       : Cx.Real_Array;
      Std_Dev : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Out_Std : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Compute Ispherical_Bessel and the standard uncertainty of each output.
   --  Formula, units and errors: as Spherical_Bessel_U, for the inverse.
   procedure Ispherical_Bessel_U
     (A       : Cx.Real_Array;
      Std_Dev : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Out_Std : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Compute the Mellin transform and the variances of each value.
   --
   --  Formula: with w_j = std_dev_j^2 exp (2 c u_j), the sum of the weights
   --  and their Fourier sum give var (re) = dln^2 / 2 (total + re),
   --  var (im) = dln^2 / 2 (total - re) and cov = dln^2 / 2 im, with the
   --  negative variances cut to 0.
   --  Units: the squares of the unit of Out_Buf for each variance.
   --  Errors: those of Mel.Mellin; Invalid_Input named "std_dev"; Length
   --  named "std_dev" or "out_var" (Mel.Scratch_Len items for Scratch).
   procedure Mellin_U
     (A       : Cx.Real_Array;
      Std_Dev : Cx.Real_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Cx.Complex_Array;
      Out_Var : in out Variance_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome);

   --  Give the standard uncertainty of the amplitude and of the phase of
   --  re + i im from the variances of re and im and their covariance.
   --
   --  Formula: r2 = x^2 + y^2; var (amplitude) = (x^2 vr + y^2 vi +
   --  2 x y c) / r2; var (phase) = (y^2 vr + x^2 vi - 2 x y c) / r2^2. The
   --  work is in Long_Float; a negative variance is cut to 0 and the square
   --  root is taken.
   --  Units: Amplitude has the unit of re; Phase is in radians.
   --  Errors: Invalid_Input named "y" when a value is not finite, a
   --  variance is negative, or the value is zero within its uncertainty
   --  (r2 <= vr + vi). Amplitude and Phase are 0 on an error.
   procedure Amplitude_Phase_Std
     (Re        : Real;
      Im        : Real;
      Var_Re    : Real;
      Var_Im    : Real;
      Cov       : Real;
      Amplitude : out Real;
      Phase     : out Real;
      Status    : out Outcome);

end Ricemath_Fftlog.Uncertainty;
