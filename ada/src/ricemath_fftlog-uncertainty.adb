with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Fftlog.Uncertainty
  with SPARK_Mode => Off
is

   use Cx;

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);

   --  The shape of the weights and the direction of one variance call.
   type Plan is record
      Tilt      : Long_Float;
      Log_Scale : Long_Float;
      Inverse   : Boolean;
   end record;

   --  The rule of the uncertainties: one item or N items, finite, not
   --  negative.
   function Check_Sigma (Sigma : Real_Array; N : Natural) return Outcome;

   --  The square root of V in Real, or 0 for a value that is not positive.
   function Deviation (V : Real) return Real;

   --  The shared body of the four log transforms: the checks, the variance,
   --  then the transform itself.
   procedure Log_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      P       : Plan;
      Spher   : Boolean;
      L       : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome);

   --  The input rule: A is nonempty and finite.
   function Samples_Ok (A : Real_Array) return Boolean;

   --  The variance of sample I: the square of its uncertainty in Long_Float,
   --  rounded once to Real. A single item is used for every sample.
   function Square (Sigma : Real_Array; I : Natural) return Real;

   --  The kernel of the convolution: the squared Fourier transform of the
   --  coefficients, in H, with the real Nyquist item for an even N.
   procedure Squared_Kernel
     (H       : in out Complex_Array;
      Work    : in out Complex_Array;
      Mu      : Real;
      Bias    : Real;
      Dln     : Real;
      Offset  : Real;
      Inverse : Boolean;
      Status  : out Outcome);

   --  The exact variance of one transform, for the order Mu.
   procedure Variance_Of
     (A       : Real_Array;
      Sigma   : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      P       : Plan;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome);

   --  Weight the convolution into the standard uncertainties.
   procedure Weigh_Deviations
     (V       : Complex_Array;
      Q       : Long_Float;
      Dln     : Real;
      Offset  : Real;
      P       : Plan;
      Out_Std : in out Real_Array;
      Status  : out Outcome);

   --  Weight the variances of the samples into the real parts of V.
   procedure Weigh_Variances
     (Sigma  : Real_Array;
      Q      : Long_Float;
      Dln    : Real;
      Offset : Real;
      P      : Plan;
      V      : in out Complex_Array;
      Status : out Outcome);

   --  Write the variances of the Mellin values from the Fourier sum V.
   procedure Write_Variances
     (V : Complex_Array; Dln : Real; Out_Var : in out Variance_Array);

   procedure Amplitude_Phase_Std
     (Re        : Real;
      Im        : Real;
      Var_Re    : Real;
      Var_Im    : Real;
      Cov       : Real;
      Amplitude : out Real;
      Phase     : out Real;
      Status    : out Outcome)
   is
      X         : constant Long_Float := Ops.To_F64 (Re);
      Y         : constant Long_Float := Ops.To_F64 (Im);
      Vr        : constant Long_Float := Ops.To_F64 (Var_Re);
      Vi        : constant Long_Float := Ops.To_F64 (Var_Im);
      Cv        : constant Long_Float := Ops.To_F64 (Cov);
      R2        : Long_Float;
      Amp_Var   : Long_Float;
      Phase_Var : Long_Float;
   begin
      Amplitude := 0.0;
      Phase := 0.0;
      if not (Ops64.Is_Finite (X)
              and then Ops64.Is_Finite (Y)
              and then Ops64.Is_Finite (Vr)
              and then Ops64.Is_Finite (Vi)
              and then Ops64.Is_Finite (Cv))
        or else Vr < 0.0
        or else Vi < 0.0
      then
         Status :=
           Tr.Invalid ("y", "needs finite values and nonnegative variances");
         return;
      end if;
      R2 := X * X + Y * Y;
      if R2 <= Vr + Vi then
         Status := Tr.Invalid ("y", "is zero within its uncertainty");
         return;
      end if;
      Amp_Var := (X * X * Vr + Y * Y * Vi + 2.0 * X * Y * Cv) / R2;
      Phase_Var := (Y * Y * Vr + X * X * Vi - 2.0 * X * Y * Cv) / (R2 * R2);
      Amplitude :=
        Ops.From_F64
          (Ada.Numerics.Long_Elementary_Functions.Sqrt
             (Long_Float'Max (Amp_Var, 0.0)));
      Phase :=
        Ops.From_F64
          (Ada.Numerics.Long_Elementary_Functions.Sqrt
             (Long_Float'Max (Phase_Var, 0.0)));
      Status := Success;
   end Amplitude_Phase_Std;

   --  The rule of the uncertainties: one item or N items, finite, not
   --  negative.
   function Check_Sigma (Sigma : Real_Array; N : Natural) return Outcome is
   begin
      if Sigma'Length /= 1 and then Sigma'Length /= N then
         return
           Failed
             ((Kind        => Length,
               Length_Name => To_Text ("std_dev"),
               Expected    => N,
               Found       => Sigma'Length));
      end if;
      for S of Sigma loop
         if not Ops.Is_Finite (S) or else S < 0.0 then
            return Tr.Invalid ("std_dev", "must be finite and not negative");
         end if;
      end loop;
      return Success;
   end Check_Sigma;

   --  The square root of V in Real, or 0 for a value that is not positive.
   function Deviation (V : Real) return Real
   is (if V > 0.0
       then
         Ops.From_F64
           (Ada.Numerics.Long_Elementary_Functions.Sqrt (Ops.To_F64 (V)))
       else 0.0);

   procedure Fht_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Log_U
        (A,
         Std_Dev,
         Mu,
         Dln,
         Offset,
         Bias,
         (0.0, 0.0, False),
         False,
         Mu,
         Out_Buf,
         Out_Std,
         Scratch,
         Status);
   end Fht_U;

   function Fht_U_Scratch_Len (N : Natural) return Tr.Length_Result is
      Work : constant Tr.Length_Result := Tr.Work_Length (N);
   begin
      if not Work.Present or else N > (Natural'Last - Work.Count) / 2 then
         return (Present => False);
      end if;
      return (Present => True, Count => 2 * N + Work.Count);
   end Fht_U_Scratch_Len;

   procedure Ifht_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Log_U
        (A,
         Std_Dev,
         Mu,
         Dln,
         Offset,
         Bias,
         (0.0, 0.0, True),
         False,
         Mu,
         Out_Buf,
         Out_Std,
         Scratch,
         Status);
   end Ifht_U;

   procedure Ispherical_Bessel_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Log_U
        (A,
         Std_Dev,
         Sph.Order (L),
         Dln,
         Offset,
         Bias,
         (Sph.Tilt, Sph.Log_Scale, True),
         True,
         L,
         Out_Buf,
         Out_Std,
         Scratch,
         Status);
   end Ispherical_Bessel_U;

   --  The shared body of the four log transforms: the checks, the variance,
   --  then the transform itself.
   procedure Log_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      P       : Plan;
      Spher   : Boolean;
      L       : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Status := Tr.Length_Check ("out", Out_Buf'Length, A'Length);
      if not Status.Ok then
         return;
      end if;
      Variance_Of
        (A, Std_Dev, Mu, Dln, Offset, Bias, P, Out_Std, Scratch, Status);
      if not Status.Ok then
         return;
      end if;
      if Spher and then P.Inverse then
         Sph.Ispherical_Bessel
           (A, L, Dln, Offset, Bias, Out_Buf, Scratch, Status);
      elsif Spher then
         Sph.Spherical_Bessel
           (A, L, Dln, Offset, Bias, Out_Buf, Scratch, Status);
      elsif P.Inverse then
         Tr.Ifht (A, Mu, Dln, Offset, Bias, Out_Buf, Scratch, Status);
      else
         Tr.Fht (A, Mu, Dln, Offset, Bias, Out_Buf, Scratch, Status);
      end if;
   end Log_U;

   procedure Mellin_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Complex_Array;
      Out_Var : in out Variance_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome)
   is
      N      : constant Natural := A'Length;
      Ok     : Boolean;
      Needed : Natural;
   begin
      if not Samples_Ok (A) then
         Status :=
           Tr.Invalid ("a", "must be nonempty and contain finite values");
         return;
      end if;
      Status := Check_Sigma (Std_Dev, N);
      if not Status.Ok then
         return;
      end if;
      Status := Tr.Length_Check ("out_var", Out_Var'Length, N);
      if not Status.Ok then
         return;
      end if;
      Mel.Mellin (A, Dln, C, Out_Buf, Scratch, Status);
      if not Status.Ok then
         return;
      end if;
      Mel.Prepare (N, Dln, C, Scratch, Status);
      if not Status.Ok then
         return;
      end if;
      Needed := Mel.Scratch_Len (N).Count;
      declare
         First  : constant Integer := Scratch'First;
         V      : Complex_Array renames Scratch (First .. First + N - 1);
         Work   : Complex_Array renames
           Scratch (First + N .. First + Needed - 1);
         Size   : constant Long_Float := Long_Float (N);
         Center : constant Long_Float := (Size - 1.0) / 2.0;
         Index  : Long_Float := 0.0;
         W      : Real;
      begin
         for J in 0 .. N - 1 loop
            declare
               U : constant Long_Float := (Index - Center) * Ops.To_F64 (Dln);
            begin
               Tr.Weighted
                 (Square (Std_Dev, J), 2.0 * Ops.To_F64 (C) * U, W, Status);
               if not Status.Ok then
                  return;
               end if;
               V (V'First + J) := (Re => W, Im => 0.0);
               Index := Index + 1.0;
            end;
         end loop;
         Tr.Transform (V, Work, True, Ok);
         if not Ok then
            Status := Tr.Overflow;
            return;
         end if;
         Write_Variances (V, Dln, Out_Var);
      end;
      Status := Success;
   end Mellin_U;

   --  The input rule: A is nonempty and finite.
   function Samples_Ok (A : Real_Array) return Boolean is
   begin
      if A'Length = 0 then
         return False;
      end if;
      for V of A loop
         if not Ops.Is_Finite (V) then
            return False;
         end if;
      end loop;
      return True;
   end Samples_Ok;

   procedure Spherical_Bessel_U
     (A       : Real_Array;
      Std_Dev : Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Log_U
        (A,
         Std_Dev,
         Sph.Order (L),
         Dln,
         Offset,
         Bias,
         (Sph.Tilt, Sph.Log_Scale, False),
         True,
         L,
         Out_Buf,
         Out_Std,
         Scratch,
         Status);
   end Spherical_Bessel_U;

   --  The variance of sample I: the square of its uncertainty in Long_Float,
   --  rounded once to Real. A single item is used for every sample.
   function Square (Sigma : Real_Array; I : Natural) return Real is
      S : constant Long_Float :=
        Ops.To_F64
          (if Sigma'Length = 1
           then Sigma (Sigma'First)
           else Sigma (Sigma'First + I));
   begin
      return Ops.From_F64 (S * S);
   end Square;

   --  The kernel of the convolution: the squared Fourier transform of the
   --  coefficients, in H, with the real Nyquist item for an even N.
   procedure Squared_Kernel
     (H       : in out Complex_Array;
      Work    : in out Complex_Array;
      Mu      : Real;
      Bias    : Real;
      Dln     : Real;
      Offset  : Real;
      Inverse : Boolean;
      Status  : out Outcome)
   is
      N    : constant Natural := H'Length;
      Half : constant Natural := N / 2 + 1;
      Ok   : Boolean;
      Amp  : Real;
   begin
      Coef.Coefficients
        (Mu, Bias, N, Dln, Offset, H (H'First .. H'First + Half - 1), Status);
      if not Status.Ok then
         return;
      end if;
      if N mod 2 = 0 then
         H (H'First + Half - 1).Im := 0.0;
      end if;
      if Inverse then
         for I in 0 .. Half - 1 loop
            if H (H'First + I).Re = 0.0 and then H (H'First + I).Im = 0.0 then
               Status :=
                 Tr.Invalid
                   ("offset", "must give nonzero inverse coefficients");
               return;
            end if;
         end loop;
      end if;
      for J in Half .. N - 1 loop
         H (H'First + J) :=
           (Re => H (H'First + N - J).Re, Im => -H (H'First + N - J).Im);
      end loop;
      if Inverse then
         for C of H loop
            Amp := Ops.Hypot (C.Re, C.Im);
            C := (Re => (C.Re / Amp) / Amp, Im => -(C.Im / Amp) / Amp);
         end loop;
      end if;
      Tr.Transform (H, Work, True, Ok);
      if not Ok then
         Status := Tr.Overflow;
         return;
      end if;
      for C of H loop
         C := (Re => C.Re * C.Re, Im => 0.0);
      end loop;
      Tr.Transform (H, Work, False, Ok);
      Status := (if Ok then Success else Tr.Overflow);
   end Squared_Kernel;

   --  The exact variance of one transform, for the order Mu.
   procedure Variance_Of
     (A       : Real_Array;
      Sigma   : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      P       : Plan;
      Out_Std : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome)
   is
      N      : constant Natural := A'Length;
      Needed : Tr.Length_Result;
      Ok     : Boolean;
      Q      : constant Long_Float := Ops.To_F64 (Bias) + P.Tilt;
   begin
      if not Samples_Ok (A) then
         Status :=
           Tr.Invalid ("a", "must be nonempty and contain finite values");
         return;
      end if;
      Status := Check_Sigma (Sigma, N);
      if not Status.Ok then
         return;
      end if;
      Status := Tr.Length_Check ("out_std", Out_Std'Length, N);
      if not Status.Ok then
         return;
      end if;
      Needed := Fht_U_Scratch_Len (N);
      if not Needed.Present then
         Status := Tr.Overflow;
         return;
      end if;
      Status := Tr.Length_Check ("scratch", Scratch'Length, Needed.Count);
      if not Status.Ok then
         return;
      end if;
      declare
         First : constant Integer := Scratch'First;
         H     : Complex_Array renames Scratch (First .. First + N - 1);
         V     : Complex_Array renames
           Scratch (First + N .. First + 2 * N - 1);
         Work  : Complex_Array renames
           Scratch (First + 2 * N .. First + Needed.Count - 1);
      begin
         Squared_Kernel (H, Work, Mu, Bias, Dln, Offset, P.Inverse, Status);
         if not Status.Ok then
            return;
         end if;
         Weigh_Variances (Sigma, Q, Dln, Offset, P, V, Status);
         if not Status.Ok then
            return;
         end if;
         Tr.Transform (V, Work, False, Ok);
         if not Ok then
            Status := Tr.Overflow;
            return;
         end if;
         for I in 0 .. N - 1 loop
            V (V'First + I) := V (V'First + I) * H (H'First + I);
         end loop;
         Tr.Transform (V, Work, True, Ok);
         if not Ok then
            Status := Tr.Overflow;
            return;
         end if;
         Weigh_Deviations (V, Q, Dln, Offset, P, Out_Std, Status);
      end;
   end Variance_Of;

   --  Weight the convolution into the standard uncertainties.
   procedure Weigh_Deviations
     (V       : Complex_Array;
      Q       : Long_Float;
      Dln     : Real;
      Offset  : Real;
      P       : Plan;
      Out_Std : in out Real_Array;
      Status  : out Outcome)
   is
      N       : constant Natural := V'Length;
      Size    : constant Long_Float := Long_Float (N);
      Center  : constant Long_Float := (Size - 1.0) / 2.0;
      Index   : Long_Float := 0.0;
      Source  : Natural;
      X       : Long_Float;
      Exp_Val : Long_Float;
      Sum     : Real;
      W       : Real;
   begin
      Status := Success;
      for K in 0 .. N - 1 loop
         X := (Index - Center) * Ops.To_F64 (Dln);
         Exp_Val :=
           (if P.Inverse
            then Q * X
            else -Q * (X + Ops.To_F64 (Offset)) + P.Log_Scale);
         Source := (if P.Inverse then K else N - 1 - K);
         Sum := V (V'First + Source).Re;
         if not (Sum > 0.0) then
            Sum := 0.0;
         end if;
         Tr.Weighted (Sum, 2.0 * Exp_Val, W, Status);
         if not Status.Ok then
            return;
         end if;
         Out_Std (Out_Std'First + K) := Deviation (W);
         Index := Index + 1.0;
      end loop;
   end Weigh_Deviations;

   --  Weight the variances of the samples into the real parts of V.
   procedure Weigh_Variances
     (Sigma  : Real_Array;
      Q      : Long_Float;
      Dln    : Real;
      Offset : Real;
      P      : Plan;
      V      : in out Complex_Array;
      Status : out Outcome)
   is
      N       : constant Natural := V'Length;
      Size    : constant Long_Float := Long_Float (N);
      Center  : constant Long_Float := (Size - 1.0) / 2.0;
      Index   : Long_Float := 0.0;
      Source  : Natural;
      Where   : Long_Float;
      X       : Long_Float;
      Exp_Val : Long_Float;
      W       : Real;
   begin
      Status := Success;
      for J in 0 .. N - 1 loop
         Source := (if P.Inverse then N - 1 - J else J);
         Where := (if P.Inverse then Size - 1.0 - Index else Index);
         X := (Where - Center) * Ops.To_F64 (Dln);
         Exp_Val :=
           (if P.Inverse
            then Q * (X + Ops.To_F64 (Offset)) - P.Log_Scale
            else -Q * X);
         Tr.Weighted (Square (Sigma, Source), 2.0 * Exp_Val, W, Status);
         if not Status.Ok then
            return;
         end if;
         V (V'First + J) := (Re => W, Im => 0.0);
         Index := Index + 1.0;
      end loop;
   end Weigh_Variances;

   --  Write the variances of the Mellin values from the Fourier sum V.
   procedure Write_Variances
     (V : Complex_Array; Dln : Real; Out_Var : in out Variance_Array)
   is
      N           : constant Natural := V'Length;
      Size        : constant Long_Float := Long_Float (N);
      Total       : constant Long_Float := Ops.To_F64 (V (V'First).Re) * Size;
      Half_Square : constant Long_Float :=
        0.5 * Ops.To_F64 (Dln) * Ops.To_F64 (Dln);
   begin
      for M in 0 .. N - 1 loop
         declare
            Raw     : constant Complex := V (V'First + (2 * M) mod N);
            Rotated : constant Complex :=
              Raw * Mel.Phase (2.0 * Mel.Signed_Index (M, N), Size, -1.0);
            Re      : constant Long_Float := Ops.To_F64 (Rotated.Re) * Size;
            Im      : constant Long_Float := Ops.To_F64 (Rotated.Im) * Size;
            Var_Re  : constant Long_Float :=
              Long_Float'Max (Half_Square * (Total + Re), 0.0);
            Var_Im  : constant Long_Float :=
              Long_Float'Max (Half_Square * (Total - Re), 0.0);
         begin
            Out_Var (Out_Var'First + M) :=
              (Var_Re => Ops.From_F64 (Var_Re),
               Var_Im => Ops.From_F64 (Var_Im),
               Cov    => Ops.From_F64 (Half_Square * Im));
         end;
      end loop;
   end Write_Variances;

end Ricemath_Fftlog.Uncertainty;
