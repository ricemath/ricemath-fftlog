with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Fftlog.Coefficient;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Gamma;
with Ricemath_Fftlog.Grid;
with Ricemath_Fftlog.Mellin;
with Ricemath_Fftlog.Ogata;
with Ricemath_Fftlog.Spherical;
with Ricemath_Fftlog.Transform;
with Ricemath_Fftlog.Uncertainty;

package body Ricemath_Fftlog_Example is
   package Cx is new Ricemath_Fftlog.Complex_Types (Long_Float);
   package Ops is new Ricemath_Fftlog.Float_Ops (Long_Float);
   package Gam is new Ricemath_Fftlog.Gamma (Long_Float, Cx, Ops);
   package Gr is new Ricemath_Fftlog.Grid (Long_Float, Cx, Ops);
   package Tr is new Ricemath_Fftlog.Transform (Long_Float, Cx, Ops);
   package Co is new Ricemath_Fftlog.Coefficient (Long_Float, Cx, Ops);
   package Mel is new Ricemath_Fftlog.Mellin (Long_Float, Cx, Ops, Tr);
   package Sph is new Ricemath_Fftlog.Spherical (Long_Float, Cx, Ops, Tr);
   package Unc is new
     Ricemath_Fftlog.Uncertainty (Long_Float, Cx, Ops, Tr, Co, Mel, Sph);

   use type Ricemath_Fftlog.Error_Kind;

   N       : constant := 8;
   Dln     : constant Long_Float := 0.25;
   Mu      : constant Long_Float := 0.0;
   Bias    : constant Long_Float := 0.0;
   Text    : Ada.Strings.Unbounded.Unbounded_String;
   Offset  : Long_Float := 0.0;
   Points  : Cx.Real_Array (1 .. N) := [others => 1.0];
   Samples : Cx.Real_Array (1 .. N) := [others => 0.0];
   Sigma   : constant Cx.Real_Array (1 .. N) := [others => 0.01];
   Scratch : Cx.Complex_Array (1 .. 64) := [others => Cx.Zero];

   function Fmt (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fmt;

   procedure Say (Line : String) is
   begin
      Ada.Strings.Unbounded.Append (Text, Line & Ada.Characters.Latin_1.LF);
   end Say;

   function Count (L : Tr.Length_Result) return String
   is (if L.Present then Ricemath_Fftlog.Image (L.Count) else "none");

   --  True when Status is Ok; else say the error of the call Name.
   function Good
     (Name : String; Status : Ricemath_Fftlog.Outcome) return Boolean is
   begin
      if Status.Ok then
         return True;
      end if;
      Say
        (Name
         & ": error "
         & Ricemath_Fftlog.Error_Kind'Image (Status.Failure.Kind));
      return False;
   end Good;

   procedure Basic is
      Value  : Cx.Complex := Cx.Zero;
      Status : Ricemath_Fftlog.Outcome;
      Center : Long_Float := 0.0;
      Line   : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Gam.Ln_Gamma (Cx.New_Complex (0.25, 0.125), Value, Status);
      if Good ("ln_gamma", Status) then
         Say ("ln_gamma = " & Fmt (Value.Re) & " " & Fmt (Value.Im) & "i");
      end if;
      Gr.Log_Grid (1.0, Dln, Points, Status);
      if Good ("log_grid", Status) then
         for P of Points (1 .. 3) loop
            Ada.Strings.Unbounded.Append (Line, " " & Fmt (P));
         end loop;
         Say
           ("log_grid first three =" & Ada.Strings.Unbounded.To_String (Line));
      end if;
      Gr.Reciprocal_Center (1.0, 0.5, Center, Status);
      if Good ("reciprocal_center", Status) then
         Say ("reciprocal_center = " & Fmt (Center));
      end if;
      Co.Low_Ringing_Offset (Mu, Bias, Dln, 0.0, Offset, Status);
      if Good ("low_ringing_offset", Status) then
         Say ("low_ringing_offset = " & Fmt (Offset));
      end if;
      Say ("fht_scratch_len = " & Count (Tr.Fht_Scratch_Len (N)));
      Say ("mellin_scratch_len = " & Count (Mel.Scratch_Len (N)));
      Say ("fht_u_scratch_len = " & Count (Unc.Fht_U_Scratch_Len (N)));
   end Basic;

   procedure Hankel is
      Status : Ricemath_Fftlog.Outcome;
      Result : Cx.Real_Array (1 .. N) := [others => 0.0];
      Back   : Cx.Real_Array (1 .. N) := [others => 0.0];
      Coef   : Cx.Complex_Array (1 .. N / 2 + 1) := [others => Cx.Zero];
   begin
      for J in Samples'Range loop
         Samples (J) := Ops.Exp (-0.5 * Points (J) * Points (J));
      end loop;
      Co.Coefficients (Mu, Bias, N, Dln, Offset, Coef, Status);
      if Good ("coefficients", Status) then
         Say
           ("coefficients(1) = "
            & Fmt (Coef (1).Re)
            & " "
            & Fmt (Coef (1).Im)
            & "i");
      end if;
      Tr.Fht (Samples, Mu, Dln, Offset, Bias, Result, Scratch, Status);
      if Good ("fht", Status) then
         Say ("fht(1) = " & Fmt (Result (1)));
         Tr.Ifht (Result, Mu, Dln, Offset, Bias, Back, Scratch, Status);
         if Good ("ifht", Status) then
            Say ("ifht(1) = " & Fmt (Back (1)));
         end if;
      end if;
      Sph.Spherical_Bessel
        (Samples, 1.0, Dln, Offset, Bias, Result, Scratch, Status);
      if Good ("spherical_bessel", Status) then
         Say ("spherical_bessel(1) = " & Fmt (Result (1)));
         Sph.Ispherical_Bessel
           (Result, 1.0, Dln, Offset, Bias, Back, Scratch, Status);
         if Good ("ispherical_bessel", Status) then
            Say ("ispherical_bessel(1) = " & Fmt (Back (1)));
         end if;
      end if;
   end Hankel;

   function Gauss (X : Long_Float) return Long_Float
   is (Ops.Exp (-0.5 * X * X));

   procedure Mellin_And_Ogata is
      procedure Gauss_Ogata is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Gauss);
      Status : Ricemath_Fftlog.Outcome;
      Values : Cx.Complex_Array (1 .. N) := [others => Cx.Zero];
      Back   : Cx.Real_Array (1 .. N) := [others => 0.0];
      Value  : Long_Float;
      Guess  : Long_Float;
   begin
      Mel.Mellin (Samples, Dln, 1.0, Values, Scratch, Status);
      if Good ("mellin", Status) then
         Say
           ("mellin(1) = "
            & Fmt (Values (1).Re)
            & " "
            & Fmt (Values (1).Im)
            & "i");
         Mel.Inverse_Mellin (Values, Dln, 1.0, Back, Scratch, Status);
         if Good ("inverse_mellin", Status) then
            Say ("inverse_mellin(1) = " & Fmt (Back (1)));
         end if;
      end if;
      Gauss_Ogata (0, 1.0, 100, 0.005, Value, Guess, Status);
      if Good ("hankel_ogata", Status) then
         Say ("hankel_ogata = " & Fmt (Value) & " estimate " & Fmt (Guess));
      end if;
      Say
        ("bessel_j(0, 1.0) = "
         & Fmt (Ricemath_Fftlog.Ogata.Bessel_J (0, 1.0)));
   end Mellin_And_Ogata;

   procedure Uncertainty is
      Status : Ricemath_Fftlog.Outcome;
      Result : Cx.Real_Array (1 .. N) := [others => 0.0];
      Std    : Cx.Real_Array (1 .. N) := [others => 0.0];
      Values : Cx.Complex_Array (1 .. N) := [others => Cx.Zero];
      Vars   : Unc.Variance_Array (1 .. N) :=
        [others => (Var_Re => 0.0, Var_Im => 0.0, Cov => 0.0)];
      Amp    : Long_Float;
      Phase  : Long_Float;
   begin
      Unc.Fht_U
        (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("fht_u", Status) then
         Say ("fht_u(1) = " & Fmt (Result (1)) & " +- " & Fmt (Std (1)));
      end if;
      Unc.Ifht_U
        (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("ifht_u", Status) then
         Say ("ifht_u(1) = " & Fmt (Result (1)) & " +- " & Fmt (Std (1)));
      end if;
      Unc.Spherical_Bessel_U
        (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("spherical_bessel_u", Status) then
         Say
           ("spherical_bessel_u(1) = "
            & Fmt (Result (1))
            & " +- "
            & Fmt (Std (1)));
      end if;
      Unc.Ispherical_Bessel_U
        (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("ispherical_bessel_u", Status) then
         Say
           ("ispherical_bessel_u(1) = "
            & Fmt (Result (1))
            & " +- "
            & Fmt (Std (1)));
      end if;
      Unc.Mellin_U (Samples, Sigma, Dln, 1.0, Values, Vars, Scratch, Status);
      if Good ("mellin_u", Status) then
         Say ("mellin_u(1) variance of re = " & Fmt (Vars (1).Var_Re));
         Unc.Amplitude_Phase_Std
           (Values (1).Re,
            Values (1).Im,
            Vars (1).Var_Re,
            Vars (1).Var_Im,
            Vars (1).Cov,
            Amp,
            Phase,
            Status);
         if Good ("amplitude_phase_std", Status) then
            Say ("amplitude_phase_std = " & Fmt (Amp) & " " & Fmt (Phase));
         end if;
      end if;
   end Uncertainty;

   procedure Error_Case is
      Status : Ricemath_Fftlog.Outcome;
      Bad    : Cx.Real_Array (1 .. 3) := [others => 1.0];
   begin
      Gr.Log_Grid (-1.0, Dln, Bad, Status);
      if not Status.Ok
        and then Status.Failure.Kind = Ricemath_Fftlog.Invalid_Input
      then
         Say
           ("error: invalid input "
            & Ricemath_Fftlog.To_String (Status.Failure.Input_Name)
            & ", "
            & Ricemath_Fftlog.To_String (Status.Failure.Input_Reason));
      end if;
   end Error_Case;

   function Run return String is
   begin
      Text := Ada.Strings.Unbounded.Null_Unbounded_String;
      Basic;
      Hankel;
      Mellin_And_Ogata;
      Uncertainty;
      Error_Case;
      return Ada.Strings.Unbounded.To_String (Text);
   end Run;

end Ricemath_Fftlog_Example;
