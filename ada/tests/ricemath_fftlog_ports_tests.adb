with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Fftlog;  use Ricemath_Fftlog;
with Ricemath_Fftlog.Coefficient;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Fixture;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Mellin;
with Ricemath_Fftlog.Ogata;
with Ricemath_Fftlog.Spherical;
with Ricemath_Fftlog.Transform;
with Ricemath_Fftlog.Uncertainty;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Fftlog_Ports_Tests is

   package LEF renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Ada.Numerics.Pi;

   --  The input or buffer name of an error, "none" for no error.
   function Name_Of (St : Outcome) return String
   is (if St.Ok
       then "none"
       else
         (case St.Failure.Kind is
            when Invalid_Input => To_String (St.Failure.Input_Name),
            when Length        => To_String (St.Failure.Length_Name),
            when others        => "other"));

   --  The position of sample J on the grid.
   function Position (J, N : Natural; Dln : Long_Float) return Long_Float
   is ((Long_Float (J) - (Long_Float (N) - 1.0) / 2.0) * Dln);

   generic
      type Real is digits <>;
      --  The smallest limit: 0 for f64, a bound of f32 for f32.
      Floor : Long_Float;
   package Checks is
      procedure Mellin_Ports;
      procedure Spherical_Ports;
      procedure Uncertainty_Ports;
   end Checks;

   package body Checks is
      package Cx is new Ricemath_Fftlog.Complex_Types (Real);
      package Ops is new Ricemath_Fftlog.Float_Ops (Real);
      package Tr is new Ricemath_Fftlog.Transform (Real, Cx, Ops);
      package Co is new Ricemath_Fftlog.Coefficient (Real, Cx, Ops);
      package Mel is new Ricemath_Fftlog.Mellin (Real, Cx, Ops, Tr);
      package Sph is new Ricemath_Fftlog.Spherical (Real, Cx, Ops, Tr);
      package Unc is new
        Ricemath_Fftlog.Uncertainty (Real, Cx, Ops, Tr, Co, Mel, Sph);
      use Cx;

      function F (V : Long_Float) return Real renames Ops.From_F64;
      function D (V : Real) return Long_Float renames Ops.To_F64;

      --  The limit of a check: the Rust bound, or the f32 floor.
      function Lim (Base : Long_Float) return Long_Float
      is (Long_Float'Max (Base, Floor));

      Nan : constant Real := F (Fixture.Nan);
      Inf : constant Real := F (Fixture.Inf);

      procedure Near (Got, Want, Limit : Long_Float; Label : String) is
      begin
         Assert (abs (Got - Want) <= Limit, Label & " is out of its bound");
      end Near;

      procedure Is_Name (St : Outcome; Want : String; Label : String) is
      begin
         Assert (Name_Of (St) = Want, Label & ": name " & Name_Of (St));
      end Is_Name;

      --  The exact Mellin transform of 1 / (1 + x^2) at s = c + i t.
      procedure Exact (C, T : Long_Float; Re, Im : out Long_Float) is
         A  : constant Long_Float := Pi * C / 2.0;
         B  : constant Long_Float := Pi * T / 2.0;
         Xr : constant Long_Float :=
           LEF.Sin (A) * ((LEF.Exp (B) + LEF.Exp (-B)) / 2.0);
         Xi : constant Long_Float :=
           LEF.Cos (A) * ((LEF.Exp (B) - LEF.Exp (-B)) / 2.0);
         Q  : constant Long_Float := Xr * Xr + Xi * Xi;
      begin
         Re := Pi / 2.0 * Xr / Q;
         Im := -Pi / 2.0 * Xi / Q;
      end Exact;

      procedure Mellin_Scratch_Len is
         L : Tr.Length_Result := Mel.Scratch_Len (8);
      begin
         Assert (L.Present and then L.Count = 8, "scratch 8");
         L := Mel.Scratch_Len (5);
         Assert (L.Present and then L.Count = 5 + 32, "scratch 5");
         Assert (not Mel.Scratch_Len (0).Present, "scratch 0");
         Assert (not Mel.Scratch_Len (Natural'Last).Present, "scratch max");
      end Mellin_Scratch_Len;

      procedure Mellin_Exact_Pair is
         N      : constant := 512;
         Dln    : constant Long_Float := 0.1;
         C      : constant Long_Float := 1.0;
         A      : Real_Array (1 .. N);
         Out_B  : Complex_Array (1 .. N) := [others => Zero];
         Scr    : Complex_Array (1 .. 2 * N) := [others => Zero];
         St     : Outcome;
         Re, Im : Long_Float;
      begin
         for J in A'Range loop
            A (J) :=
              F (1.0 / (1.0 + LEF.Exp (2.0 * Position (J - 1, N, Dln))));
         end loop;
         Mel.Mellin (A, F (Dln), F (C), Out_B, Scr, St);
         Assert (St.Ok, "mellin");
         for M in 0 .. N / 4 - 1 loop
            Exact
              (C, 2.0 * Pi * Long_Float (M) / (Long_Float (N) * Dln), Re, Im);
            Near (D (Out_B (M + 1).Re), Re, Lim (1.0E-9), "re");
            Near (D (Out_B (M + 1).Im), Im, Lim (1.0E-9), "im");
            if M > 0 then
               Near (D (Out_B (N - M + 1).Re), Re, Lim (1.0E-9), "mirror re");
               Near (D (Out_B (N - M + 1).Im), -Im, Lim (1.0E-9), "mirror im");
            end if;
         end loop;
      end Mellin_Exact_Pair;

      procedure Mellin_Round_Trip is
         Sizes : constant array (1 .. 3) of Natural := [16, 15, 128];
      begin
         for N of Sizes loop
            declare
               A    : Real_Array (1 .. N);
               Back : Real_Array (1 .. N) := [others => 0.0];
               M    : Complex_Array (1 .. N) := [others => Zero];
               Scr  : Complex_Array (1 .. 2 * N + 64) := [others => Zero];
               St   : Outcome;
            begin
               for J in A'Range loop
                  A (J) := F (2.0 + LEF.Cos (Long_Float (J - 1)));
               end loop;
               Mel.Mellin (A, F (0.2), F (0.3), M, Scr, St);
               Assert (St.Ok, "mellin");
               Mel.Inverse_Mellin (M, F (0.2), F (0.3), Back, Scr, St);
               Assert (St.Ok, "inverse");
               for J in A'Range loop
                  Near (D (Back (J)), D (A (J)), Lim (1.0E-10), "round trip");
               end loop;
            end;
         end loop;
      end Mellin_Round_Trip;

      procedure Mellin_Rules is
         Out_B : Complex_Array (1 .. 4) := [others => Zero];
         Scr   : Complex_Array (1 .. 4) := [others => Zero];
         A     : constant Real_Array (1 .. 4) := [others => 1.0];
         Bad   : constant Real_Array (1 .. 4) := [1.0, Nan, 1.0, 1.0];
         None  : constant Real_Array (1 .. 0) := [];
         St    : Outcome;
      begin
         Mel.Mellin (None, 0.1, 0.0, Out_B, Scr, St);
         Is_Name (St, "a", "empty");
         Mel.Mellin (Bad, 0.1, 0.0, Out_B, Scr, St);
         Is_Name (St, "a", "nan");
         Mel.Mellin (A, 0.0, 0.0, Out_B, Scr, St);
         Is_Name (St, "dln", "dln");
         Mel.Mellin (A, 0.1, Nan, Out_B, Scr, St);
         Is_Name (St, "c", "c");
         Mel.Mellin (A, 0.1, 0.0, Out_B (1 .. 2), Scr, St);
         Is_Name (St, "out", "out");
         Assert
           (not St.Ok and then St.Failure.Kind = Length, "out is a length");
         Mel.Mellin (A, 0.1, 0.0, Out_B, Scr (1 .. 1), St);
         Is_Name (St, "scratch", "scratch");
      end Mellin_Rules;

      procedure Inverse_Mellin_Rules is
         Out_R : Real_Array (1 .. 4) := [others => 0.0];
         Scr   : Complex_Array (1 .. 4) := [others => Zero];
         M     : Complex_Array (1 .. 4) := [others => Zero];
         None  : constant Complex_Array (1 .. 0) := [];
         St    : Outcome;
      begin
         Mel.Inverse_Mellin (None, 0.1, 0.0, Out_R, Scr, St);
         Is_Name (St, "m", "empty");
         M (3).Im := Inf;
         Mel.Inverse_Mellin (M, 0.1, 0.0, Out_R, Scr, St);
         Is_Name (St, "m", "infinite");
         M (3).Im := 0.0;
         Mel.Inverse_Mellin (M, 0.1, 0.0, Out_R (1 .. 1), Scr, St);
         Is_Name (St, "out", "short out");
         Mel.Inverse_Mellin (M, -1.0, 0.0, Out_R, Scr, St);
         Is_Name (St, "dln", "dln");
      end Inverse_Mellin_Rules;

      procedure Mellin_Ports is
      begin
         Mellin_Scratch_Len;
         Mellin_Exact_Pair;
         Mellin_Round_Trip;
         Mellin_Rules;
         Inverse_Mellin_Rules;
      end Mellin_Ports;

      procedure Spherical_Gaussian (L : Long_Float) is
         N      : constant := 256;
         Dln    : constant Long_Float := 0.1;
         A      : Real_Array (1 .. N);
         Out_B  : Real_Array (1 .. N) := [others => 0.0];
         Scr    : Complex_Array (1 .. 2 * N) := [others => Zero];
         St     : Outcome;
         Picked : Natural := 0;
      begin
         for J in A'Range loop
            declare
               R : constant Long_Float := LEF.Exp (Position (J - 1, N, Dln));
            begin
               A (J) := F (R**Integer (L + 2.0) * LEF.Exp (-0.5 * R * R));
            end;
         end loop;
         Sph.Spherical_Bessel (A, F (L), F (Dln), 0.0, 0.0, Out_B, Scr, St);
         Assert (St.Ok, "spherical");
         for J in A'Range loop
            declare
               X : constant Long_Float := Position (J - 1, N, Dln);
               K : constant Long_Float := LEF.Exp (X);
            begin
               if abs X < 2.0 then
                  Picked := Picked + 1;
                  Near
                    (D (Out_B (J)),
                     LEF.Sqrt (Pi / 2.0)
                     * K**Integer (L + 1.0)
                     * LEF.Exp (-0.5 * K * K),
                     Lim (1.0E-5),
                     "gaussian");
               end if;
            end;
         end loop;
         Assert (Picked > 0, "gaussian rows");
      end Spherical_Gaussian;

      procedure Spherical_Round_Trip is
         Sizes  : constant array (1 .. 3) of Natural := [16, 17, 64];
         Orders : constant array (1 .. 3) of Long_Float := [0.0, 1.0, 3.0];
      begin
         for N of Sizes loop
            declare
               Len         : constant Tr.Length_Result :=
                 Tr.Fht_Scratch_Len (N);
               A           : Real_Array (1 .. N);
               Out_B, Back : Real_Array (1 .. N) := [others => 0.0];
               Scr         : Complex_Array (1 .. Len.Count) :=
                 [others => Zero];
               St          : Outcome;
            begin
               for J in A'Range loop
                  A (J) := F (1.0 + LEF.Sin (Long_Float (J - 1) * 0.7));
               end loop;
               for L of Orders loop
                  Sph.Spherical_Bessel
                    (A, F (L), F (0.1), F (0.2), F (0.1), Out_B, Scr, St);
                  Assert (St.Ok, "spherical");
                  Sph.Ispherical_Bessel
                    (Out_B, F (L), F (0.1), F (0.2), F (0.1), Back, Scr, St);
                  Assert (St.Ok, "ispherical");
                  for J in A'Range loop
                     Near
                       (D (Back (J)), D (A (J)), Lim (1.0E-9), "round trip");
                  end loop;
               end loop;
            end;
         end loop;
      end Spherical_Round_Trip;

      procedure Spherical_Rules is
         Out_B : Real_Array (1 .. 4) := [others => 0.0];
         Scr   : Complex_Array (1 .. 8) := [others => Zero];
         Bad   : constant Real_Array (1 .. 4) := [1.0, Nan, 1.0, 1.0];
         One   : constant Real_Array (1 .. 4) := [others => 1.0];
         St    : Outcome;
      begin
         Sph.Spherical_Bessel (Bad, 0.0, 0.1, 0.0, 0.0, Out_B, Scr, St);
         Is_Name (St, "a", "a");
         Sph.Spherical_Bessel
           (One, 0.0, 0.1, 0.0, 0.0, Out_B, Scr (1 .. 2), St);
         Is_Name (St, "scratch", "scratch");
         Sph.Ispherical_Bessel
           (One, 0.0, 0.1, 0.0, 0.0, Out_B (1 .. 2), Scr, St);
         Is_Name (St, "out", "out");
         Assert (Sph.Order (1.0) = F (1.5), "order");
      end Spherical_Rules;

      procedure Spherical_Ports is
      begin
         Spherical_Gaussian (0.0);
         Spherical_Gaussian (1.0);
         Spherical_Gaussian (2.0);
         Spherical_Round_Trip;
         Spherical_Rules;
      end Spherical_Ports;

      --  The four real transforms: 1 fht, 2 ifht, 3 spherical, 4 ispherical.
      subtype Which is Positive range 1 .. 4;
      type Params is array (1 .. 4) of Real;  --  mu or l, dln, offset, bias

      procedure Plain
        (W     : Which;
         A     : Real_Array;
         P     : Params;
         Out_B : in out Real_Array;
         Scr   : in out Complex_Array;
         St    : out Outcome) is
      begin
         case W is
            when 1 =>
               Tr.Fht (A, P (1), P (2), P (3), P (4), Out_B, Scr, St);

            when 2 =>
               Tr.Ifht (A, P (1), P (2), P (3), P (4), Out_B, Scr, St);

            when 3 =>
               Sph.Spherical_Bessel
                 (A, P (1), P (2), P (3), P (4), Out_B, Scr, St);

            when 4 =>
               Sph.Ispherical_Bessel
                 (A, P (1), P (2), P (3), P (4), Out_B, Scr, St);
         end case;
      end Plain;

      procedure With_Std
        (W     : Which;
         A, Sd : Real_Array;
         P     : Params;
         Out_B : in out Real_Array;
         Out_S : in out Real_Array;
         Scr   : in out Complex_Array;
         St    : out Outcome) is
      begin
         case W is
            when 1 =>
               Unc.Fht_U
                 (A, Sd, P (1), P (2), P (3), P (4), Out_B, Out_S, Scr, St);

            when 2 =>
               Unc.Ifht_U
                 (A, Sd, P (1), P (2), P (3), P (4), Out_B, Out_S, Scr, St);

            when 3 =>
               Unc.Spherical_Bessel_U
                 (A, Sd, P (1), P (2), P (3), P (4), Out_B, Out_S, Scr, St);

            when 4 =>
               Unc.Ispherical_Bessel_U
                 (A, Sd, P (1), P (2), P (3), P (4), Out_B, Out_S, Scr, St);
         end case;
      end With_Std;

      --  Fht_U and the others: same output as the plain function, variance
      --  equal to the direct sum over unit vectors, one value for all.
      procedure Check_Case (W : Which; N : Positive; P : Params) is
         Len                            : constant Tr.Length_Result :=
           Unc.Fht_U_Scratch_Len (N);
         A, Sd                          : Real_Array (1 .. N);
         Out_B, Base, Std, Std_One, Col : Real_Array (1 .. N) :=
           [others => 0.0];
         Direct                         : array (1 .. N) of Long_Float :=
           [others => 0.0];
         Scr                            : Complex_Array (1 .. Len.Count) :=
           [others => Zero];
         St                             : Outcome;
         Top                            : Long_Float := 0.0;
      begin
         for J in A'Range loop
            A (J) := F (1.0 + LEF.Sin (Long_Float (J - 1) * 0.9));
            Sd (J) := F (0.1 + 0.05 * LEF.Cos (Long_Float (J - 1) * 1.3));
         end loop;
         With_Std (W, A, Sd, P, Out_B, Std, Scr, St);
         Assert (St.Ok, "with std");
         Plain (W, A, P, Base, Scr, St);
         Assert (St.Ok, "plain");
         Assert (Out_B = Base, "output differs from the plain function");
         for J in A'Range loop
            declare
               Unit : Real_Array (1 .. N) := [others => 0.0];
            begin
               Unit (J) := 1.0;
               Plain (W, Unit, P, Col, Scr, St);
               Assert (St.Ok, "unit");
               for I in Col'Range loop
                  Direct (I) := Direct (I) + (D (Col (I)) * D (Sd (J)))**2;
               end loop;
            end;
         end loop;
         for V of Direct loop
            Top := Long_Float'Max (Top, V);
         end loop;
         for I in Std'Range loop
            Near (D (Std (I))**2, Direct (I), Lim (1.0E-9) * Top, "variance");
         end loop;
         With_Std (W, A, [1 => F (0.1)], P, Out_B, Std_One, Scr, St);
         Assert (St.Ok, "one value");
         With_Std (W, A, [1 .. N => F (0.1)], P, Out_B, Std, Scr, St);
         Assert (St.Ok, "all values");
         Assert (Std_One = Std, "one value differs from all values");
         With_Std (W, A, [1 => 0.0], P, Out_B, Std, Scr, St);
         Assert (St.Ok, "zero");
         for V of Std loop
            Assert (V = 0.0, "zero uncertainty gave a value");
         end loop;
      end Check_Case;

      procedure Variance_Matches_Direct_Sum is
         Sizes : constant array (1 .. 3) of Positive := [8, 9, 20];
      begin
         for N of Sizes loop
            for W in Which loop
               Check_Case (W, N, [F (0.5), F (0.2), F (0.1), F (0.3)]);
               Check_Case (W, N, [F (1.0), F (0.15), 0.0, 0.0]);
            end loop;
         end loop;
      end Variance_Matches_Direct_Sum;

      procedure Std_Dev_Rules is
         N          : constant := 8;
         Len        : constant Tr.Length_Result := Unc.Fht_U_Scratch_Len (N);
         A          : constant Real_Array (1 .. N) := [others => 1.0];
         Out_B, Std : Real_Array (1 .. N) := [others => 0.0];
         Scr        : Complex_Array (1 .. Len.Count) := [others => Zero];
         P          : constant Params := [0.5, 0.2, 0.0, 0.0];
         St         : Outcome;
         Neg        : constant Real_Array (1 .. N) := [others => -0.1];
         Nans       : constant Real_Array (1 .. N) := [others => Nan];
         Short      : constant Real_Array (1 .. N - 1) := [others => 0.1];
      begin
         for W in Which loop
            With_Std (W, A, Neg, P, Out_B, Std, Scr, St);
            Is_Name (St, "std_dev", "negative");
            With_Std (W, A, Nans, P, Out_B, Std, Scr, St);
            Is_Name (St, "std_dev", "nan");
            With_Std (W, A, [1 => Inf], P, Out_B, Std, Scr, St);
            Is_Name (St, "std_dev", "inf");
            With_Std (W, A, Short, P, Out_B, Std, Scr, St);
            Is_Name (St, "std_dev", "short");
         end loop;
         Unc.Fht_U
           (A, [1 => 0.1], 0.5, 0.2, 0.0, 0.0, Out_B, Std (1 .. 2), Scr, St);
         Is_Name (St, "out_std", "out_std");
      end Std_Dev_Rules;

      procedure Scratch_Len is
         L : Tr.Length_Result := Unc.Fht_U_Scratch_Len (8);
      begin
         Assert (L.Present and then L.Count = 16, "scratch 8");
         L := Unc.Fht_U_Scratch_Len (5);
         Assert (L.Present and then L.Count = 10 + 32, "scratch 5");
         Assert (not Unc.Fht_U_Scratch_Len (0).Present, "scratch 0");
         Assert
           (not Unc.Fht_U_Scratch_Len (Natural'Last / 2).Present,
            "scratch overflow");
      end Scratch_Len;

      procedure Mellin_Direct (N : Positive) is
         Dln              : constant Real := F (0.2);
         C                : constant Real := F (0.4);
         Len              : constant Tr.Length_Result := Mel.Scratch_Len (N);
         A, Sd            : Real_Array (1 .. N);
         Out_B, Base, Col : Complex_Array (1 .. N) := [others => Zero];
         Var              : Unc.Variance_Array (1 .. N) :=
           [others => (0.0, 0.0, 0.0)];
         Direct           : array (1 .. N, 1 .. 3) of Long_Float :=
           [others => [others => 0.0]];
         Scr              : Complex_Array (1 .. Len.Count) := [others => Zero];
         St               : Outcome;
         Top              : Long_Float := 0.0;
      begin
         for J in A'Range loop
            A (J) := F (1.0 + LEF.Sin (Long_Float (J - 1) * 0.9));
            Sd (J) := F (0.1 + 0.05 * LEF.Cos (Long_Float (J - 1)));
         end loop;
         Unc.Mellin_U (A, Sd, Dln, C, Out_B, Var, Scr, St);
         Assert (St.Ok, "mellin_u");
         Mel.Mellin (A, Dln, C, Base, Scr, St);
         Assert (Out_B = Base, "output differs from Mellin");
         for J in A'Range loop
            declare
               Unit : Real_Array (1 .. N) := [others => 0.0];
               S    : constant Long_Float := D (Sd (J));
            begin
               Unit (J) := 1.0;
               Mel.Mellin (Unit, Dln, C, Col, Scr, St);
               for I in Col'Range loop
                  Direct (I, 1) := Direct (I, 1) + (D (Col (I).Re) * S)**2;
                  Direct (I, 2) := Direct (I, 2) + (D (Col (I).Im) * S)**2;
                  Direct (I, 3) :=
                    Direct (I, 3) + D (Col (I).Re) * D (Col (I).Im) * S * S;
               end loop;
            end;
         end loop;
         for I in 1 .. N loop
            Top :=
              Long_Float'Max
                (Top, Long_Float'Max (Direct (I, 1), Direct (I, 2)));
         end loop;
         for I in 1 .. N loop
            Near
              (D (Var (I).Var_Re),
               Direct (I, 1),
               Lim (1.0E-9) * Top,
               "var re");
            Near
              (D (Var (I).Var_Im),
               Direct (I, 2),
               Lim (1.0E-9) * Top,
               "var im");
            Near (D (Var (I).Cov), Direct (I, 3), Lim (1.0E-9) * Top, "cov");
         end loop;
         Unc.Mellin_U (A, [1 => 0.0], Dln, C, Out_B, Var, Scr, St);
         Assert (St.Ok, "zero std");
         for V of Var loop
            Assert
              (abs D (V.Var_Re) < 1.0E-30
               and then abs D (V.Var_Im) < 1.0E-30
               and then abs D (V.Cov) < 1.0E-30,
               "zero uncertainty gave a value");
         end loop;
      end Mellin_Direct;

      procedure Mellin_U_Rules is
         N     : constant := 8;
         Len   : constant Tr.Length_Result := Mel.Scratch_Len (N);
         A     : constant Real_Array (1 .. N) := [others => 1.0];
         M     : Complex_Array (1 .. N) := [others => Zero];
         Var   : Unc.Variance_Array (1 .. N) := [others => (0.0, 0.0, 0.0)];
         Scr   : Complex_Array (1 .. Len.Count) := [others => Zero];
         St    : Outcome;
         Nans  : constant Real_Array (1 .. N) := [others => Nan];
         Short : constant Real_Array (1 .. N - 1) := [others => 0.1];
      begin
         Unc.Mellin_U (A, Nans, 0.2, 0.0, M, Var, Scr, St);
         Is_Name (St, "std_dev", "nan");
         Unc.Mellin_U (A, Short, 0.2, 0.0, M, Var, Scr, St);
         Is_Name (St, "std_dev", "short");
         Unc.Mellin_U (A, [1 => 0.1], 0.2, 0.0, M, Var (1 .. 2), Scr, St);
         Is_Name (St, "out_var", "out_var");
      end Mellin_U_Rules;

      procedure Amplitude_Phase is
         Amp, Ph : Real;
         St      : Outcome;
      begin
         Unc.Amplitude_Phase_Std (3.0, 4.0, 0.01, 0.01, 0.0, Amp, Ph, St);
         Assert (St.Ok, "amplitude");
         Near (D (Amp), 0.1, Lim (1.0E-12), "amplitude");
         Near (D (Ph), 0.02, Lim (1.0E-12), "phase");
         Unc.Amplitude_Phase_Std (0.01, 0.0, 0.01, 0.01, 0.0, Amp, Ph, St);
         Is_Name (St, "y", "zero within uncertainty");
         Unc.Amplitude_Phase_Std (1.0, 0.0, -1.0, 0.0, 0.0, Amp, Ph, St);
         Is_Name (St, "y", "negative variance");
         Unc.Amplitude_Phase_Std (Nan, 0.0, 0.0, 0.0, 0.0, Amp, Ph, St);
         Is_Name (St, "y", "nan");
      end Amplitude_Phase;

      procedure Uncertainty_Ports is
         Sizes : constant array (1 .. 3) of Positive := [8, 9, 16];
      begin
         Variance_Matches_Direct_Sum;
         Std_Dev_Rules;
         Scratch_Len;
         for N of Sizes loop
            Mellin_Direct (N);
         end loop;
         Mellin_U_Rules;
         Amplitude_Phase;
      end Uncertainty_Ports;
   end Checks;

   package Single is new Checks (Float, 1.0E-3);
   package Double is new Checks (Long_Float, 0.0);

   procedure Test_Mellin_Double (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Double.Mellin_Ports;
   end Test_Mellin_Double;

   procedure Test_Mellin_Single (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Single.Mellin_Ports;
   end Test_Mellin_Single;

   procedure Test_Spherical_Double
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Double.Spherical_Ports;
   end Test_Spherical_Double;

   procedure Test_Spherical_Single
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Single.Spherical_Ports;
   end Test_Spherical_Single;

   procedure Test_Uncertainty_Double
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Double.Uncertainty_Ports;
   end Test_Uncertainty_Double;

   procedure Test_Uncertainty_Single
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Single.Uncertainty_Ports;
   end Test_Uncertainty_Single;

   --  The Rust tests of ogata.rs: exact pairs, input rules, Bessel values.
   procedure Gauss_Pairs is
      function Gauss (X : Long_Float) return Long_Float
      is (LEF.Exp (-0.5 * X * X));
      function X_Gauss (X : Long_Float) return Long_Float
      is (X * Gauss (X));
      function Slow (X : Long_Float) return Long_Float
      is (LEF."**" (1.0 + X * X, -1.5));
      procedure H0 is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Gauss);
      procedure H1 is new Ricemath_Fftlog.Ogata.Hankel_Ogata (X_Gauss);
      procedure H2 is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Slow);
      Ks   : constant array (1 .. 3) of Long_Float := [0.3, 1.0, 2.5];
      V, E : Long_Float;
      St   : Outcome;
   begin
      for K of Ks loop
         H0 (0, K, 2000, 0.005, V, E, St);
         Assert (St.Ok, "nu 0");
         Assert (abs (V - LEF.Exp (-0.5 * K * K)) <= 1.0E-6, "nu=0");
         Assert (abs E <= 1.0E-5, "error estimate");
         H1 (1, K, 2000, 0.005, V, E, St);
         Assert (St.Ok, "nu 1");
         Assert (abs (V - K * LEF.Exp (-0.5 * K * K)) <= 1.0E-6, "nu=1");
         H2 (0, K, 2000, 0.005, V, E, St);
         Assert (St.Ok, "slow");
         Assert (abs (V - LEF.Exp (-K)) <= 1.0E-5, "slow");
      end loop;
   end Gauss_Pairs;

   procedure Ogata_Rules is
      function Id (X : Long_Float) return Long_Float
      is (X);
      function Nan_F (X : Long_Float) return Long_Float
      is (X - X + Fixture.Nan);
      procedure Ok is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Id);
      procedure Bad is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Nan_F);
      V, E : Long_Float;
      St   : Outcome;
   begin
      Ok (-1, 1.0, 10, 0.1, V, E, St);
      Assert (Name_Of (St) = "nu", "nu");
      Ok (0, 0.0, 10, 0.1, V, E, St);
      Assert (Name_Of (St) = "k", "k");
      Ok (0, 1.0, 0, 0.1, V, E, St);
      Assert (Name_Of (St) = "n", "n");
      Ok (0, 1.0, 10, Fixture.Nan, V, E, St);
      Assert (Name_Of (St) = "h", "h");
      Bad (0, 1.0, 10, 0.1, V, E, St);
      Assert (Name_Of (St) = "f", "f");
   end Ogata_Rules;

   procedure Bessel_Values is
      use Ricemath_Fftlog.Ogata;
   begin
      Assert
        (abs (Bessel_J (0, 1.0) - 0.7651976865579666) <= 1.0E-12, "J0(1)");
      Assert
        (abs (Bessel_J (1, 1.0) - 0.4400505857449335) <= 1.0E-12, "J1(1)");
      Assert
        (abs (Bessel_J (0, 10.0) - (-0.2459357644513483)) <= 1.0E-12,
         "J0(10)");
      Assert
        (abs (Bessel_J (1, 10.0) - 0.04347274616886144) <= 1.0E-12, "J1(10)");
   end Bessel_Values;

   procedure Test_Ogata (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Bessel_Values;
      Gauss_Pairs;
      Ogata_Rules;
   end Test_Ogata;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Mellin_Double'Access, "Mellin ports in f64");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Mellin_Single'Access, "Mellin ports in f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Ogata'Access, "Ogata ports in f64");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Spherical_Double'Access, "Spherical ports in f64");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Spherical_Single'Access, "Spherical ports in f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Uncertainty_Double'Access, "Uncertainty ports in f64");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Uncertainty_Single'Access, "Uncertainty ports in f32");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ports of mellin, ogata, spherical, uncertainty");
   end Name;

end Ricemath_Fftlog_Ports_Tests;
