with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Fftlog;  use Ricemath_Fftlog;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Fixture;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Coefficient;
with Ricemath_Fftlog.Gamma;
with Ricemath_Fftlog.Grid;
with Ricemath_Fftlog.Transform;
with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Ricemath_Fftlog_Tests is

   package Fixture renames Ricemath_Fftlog.Fixture;
   package Single_Ops is new Ricemath_Fftlog.Float_Ops (Float);

   package Single is new Ricemath_Fftlog.Complex_Types (Float);
   package Double is new Ricemath_Fftlog.Complex_Types (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The version of Cargo.toml.
      Assert
        (To_String (To_Text (Version)) = "0.1.0",
         "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Invalid : constant Error :=
        (Kind         => Invalid_Input,
         Input_Name   => To_Text ("n"),
         Input_Reason => To_Text ("must be at least 2"));
      Wrong   : constant Error :=
        (Kind        => Length,
         Length_Name => To_Text ("a"),
         Expected    => 8,
         Found       => 3);
      Over    : constant Error :=
        (Kind => Overflow, Function_Name => To_Text ("fht_scratch_len"));
      Failed  : constant Error := (Kind => Write);
   begin
      Assert (Error_Text (Invalid) = "n: must be at least 2", "InvalidInput");
      Assert (Error_Text (Wrong) = "a: length 3, expected 8", "Length");
      Assert
        (Error_Text (Over) = "fht_scratch_len: the value does not fit",
         "Overflow");
      Assert (Error_Text (Failed) = "the writer reported an error", "Write");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Single.Zero.Re = 0.0 and then Single.Zero.Im = 0.0,
         "Complex::ZERO for Float");
      Assert
        (Double.Zero.Re = 0.0 and then Double.Zero.Im = 0.0,
         "Complex::ZERO for Long_Float");
      Assert (Double.New_Complex (1.0, 2.0).Im = 2.0, "new keeps im");
   end Test_Constants;

   --  The fixture reader gives the 146 rows of the Go reader.
   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture.Table := Fixture.Read (Fixture.Values_Path);
   begin
      Assert (Natural (Tab.Rows.Length) = 146, "row count");
      Assert (Natural (Tab.Columns.Length) = 5, "column count");
      Assert
        (Natural (Fixture.Rows (Tab, "ln_gamma").Length) = 72, "ln_gamma");
      Assert
        (Natural (Fixture.Rows (Tab, "low_ringing_offset").Length) = 18,
         "low_ringing_offset");
      Assert (Natural (Fixture.Rows (Tab, "fht").Length) = 18, "fht");
      Assert
        (Natural (Fixture.Rows (Tab, "coefficients").Length) = 36, "coef");
      Assert
        (Natural (Fixture.Rows (Tab, "gaussian_pair").Length) = 2, "gauss");
   end Test_Fixture_Rows;

   --  A bad row raises an error that names the line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/tests/bad_row.tsv";
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         Tab : constant Fixture.Table := Fixture.Read (Path);
      begin
         Assert (Natural (Tab.Rows.Length) = 3, "unreachable");
      end;
   exception
      when E : Fixture.Fixture_Error =>
         Seen := True;
         Assert
           (Ada.Exceptions.Exception_Message (E)
            = Path & ":4: 1 fields, expected 2",
            "message: " & Ada.Exceptions.Exception_Message (E));
         Assert (Seen, "error seen");
   end Test_Bad_Row;

   --  The number syntax of the fixtures.
   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      List : constant Fixture.Float_Vectors.Vector := Fixture.List ("1,,2.5,");
   begin
      Assert (Natural (List.Length) = 2 and then List (2) = 2.5, "list");
      Assert (Fixture.Parse_Float ("-inf") = -Fixture.Inf, "-inf");
      Assert
        (Fixture.Parse_Float ("nan") /= Fixture.Parse_Float ("nan"), "nan");
      Assert (Fixture.Parse_Float ("1e-3") = 1.0E-3, "exponent");
      begin
         declare
            V : constant Long_Float := Fixture.Parse_Float ("x");
         begin
            Assert (V = 0.0, "bad number must raise");
         end;
      exception
         when Fixture.Fixture_Error =>
            null;
      end;
   end Test_Parse;

   --  The float helpers agree with the Go helpers (go/complex_test.go).
   generic
      type Real is digits <>;
      Eps : Real;
   procedure Check_Helpers;

   procedure Check_Helpers is
      package Ops is new Ricemath_Fftlog.Float_Ops (Real);
   begin
      Assert (Ops.Epsilon = Eps, "epsilon");
      Assert (Ops.Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert (Ops.Hypot (-3.0, 0.0) = 3.0, "hypot axis");
      Assert
        (Ops.Hypot (Real'Last / 2.0, Real'Last / 2.0) > Real'Last / 2.0,
         "hypot no overflow");
      Assert
        (abs (Ops.Atan2 (0.0, -1.0) - 3.14159265358979323846) < 8.0 * Eps,
         "atan2");
      Assert (Ops.Atan2 (0.0, 0.0) = 0.0, "atan2 origin");
      Assert (Ops.Ln (1.0) = 0.0, "ln");
      Assert (abs (Ops.Ln (2.0) - 0.69314718055994530942) < 8.0 * Eps, "ln 2");
      Assert (Ops.Is_Finite (1.0), "finite");
      Assert (not Ops.Is_Finite (Ops.From_F64 (Fixture.Inf)), "inf");
      Assert (not Ops.Is_Finite (Ops.From_F64 (Fixture.Nan)), "nan");
      Assert (Ops.To_F64 (Ops.From_F64 (0.5)) = 0.5, "round trip");
   end Check_Helpers;

   procedure Check_Single is new Check_Helpers (Float, 2.0**(-23));
   procedure Check_Double is new Check_Helpers (Long_Float, 2.0**(-52));

   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Single;
      Check_Double;
      Assert
        (Long_Float (Single_Ops.From_F64 (0.1)) /= 0.1,
         "From_F64 rounds to Float");
   end Test_Float_Ops;

   --  The replay accepts the right values and rejects a wrong value.
   function Right
     (Args   : Fixture.Text_Vectors.Vector;
      Values : out Fixture.Float_Vectors.Vector) return Boolean
   is
      pragma Unreferenced (Args);
   begin
      Values := Fixture.List ("");
      return True;
   end Right;

   function Replay_Right is new Fixture.Replay (Right);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Fixture.Table := Fixture.Read (Fixture.Values_Path);
      Rep  : Fixture.Report;
      Seen : Boolean := False;
   begin
      Rep := Replay_Right (Tab, "ln_gamma", 64.0, 2.0**(-52));
      Assert (Rep.Rows = 72, "rows");
      Assert (not Rep.Failed.Is_Empty, "empty answers must fail");
      begin
         Rep := Replay_Right (Tab, "no_such_function", 1.0, 1.0);
      exception
         when Fixture.Fixture_Error =>
            Seen := True;
      end;
      Assert (Seen, "a function with no row must fail");
   end Test_Replay;

   --  True when S is the error of this kind that names Name.
   function Is_Named
     (S : Outcome; Kind : Error_Kind; Name : String) return Boolean is
   begin
      if S.Ok or else S.Failure.Kind /= Kind then
         return False;
      end if;
      case Kind is
         when Invalid_Input =>
            return To_String (S.Failure.Input_Name) = Name;

         when Length        =>
            return To_String (S.Failure.Length_Name) = Name;

         when Overflow      =>
            return To_String (S.Failure.Function_Name) = Name;

         when Write         =>
            return False;
      end case;
   end Is_Named;

   --  The tests of gamma, grid, coefficient and transform in one precision.
   --  Eps is the epsilon of Real, as the Rust T::EPSILON.
   generic
      type Real is digits <>;
      Eps : Long_Float;
   procedure Check_Library;

   procedure Check_Library is
      package Cx is new Ricemath_Fftlog.Complex_Types (Real);
      package Ops is new Ricemath_Fftlog.Float_Ops (Real);
      package G is new Ricemath_Fftlog.Gamma (Real, Cx, Ops);
      package Gr is new Ricemath_Fftlog.Grid (Real, Cx, Ops);
      package Co is new Ricemath_Fftlog.Coefficient (Real, Cx, Ops);
      package Tr is new Ricemath_Fftlog.Transform (Real, Cx, Ops);
      use Cx;

      Tab : constant Fixture.Table := Fixture.Read (Fixture.Values_Path);

      function F (V : Long_Float) return Real renames Ops.From_F64;

      function D (V : Real) return Long_Float renames Ops.To_F64;

      function Arg
        (Args : Fixture.Text_Vectors.Vector; I : Positive) return Real
      is (F
            (Fixture.Parse_Float
               (Ada.Strings.Unbounded.To_String (Args (I)))));

      function Run_Gamma
        (Args   : Fixture.Text_Vectors.Vector;
         Values : out Fixture.Float_Vectors.Vector) return Boolean
      is
         V  : Complex := Zero;
         St : Outcome;
      begin
         G.Ln_Gamma ((Re => Arg (Args, 1), Im => Arg (Args, 2)), V, St);
         if not St.Ok then
            return False;
         end if;
         Values.Append (D (V.Re));
         Values.Append (D (V.Im));
         return True;
      end Run_Gamma;

      function Run_Coefficients
        (Args   : Fixture.Text_Vectors.Vector;
         Values : out Fixture.Float_Vectors.Vector) return Boolean
      is
         N   : constant Natural := Natural (D (Arg (Args, 3)));
         Buf : Complex_Array (1 .. N / 2 + 1) := [others => Zero];
         St  : Outcome;
      begin
         Co.Coefficients
           (Arg (Args, 1),
            Arg (Args, 2),
            N,
            Arg (Args, 4),
            Arg (Args, 5),
            Buf,
            St);
         if not St.Ok then
            return False;
         end if;
         for Z of Buf loop
            Values.Append (D (Z.Re));
            Values.Append (D (Z.Im));
         end loop;
         return True;
      end Run_Coefficients;

      function Run_Offset
        (Args   : Fixture.Text_Vectors.Vector;
         Values : out Fixture.Float_Vectors.Vector) return Boolean
      is
         V  : Real := 0.0;
         St : Outcome;
      begin
         Co.Low_Ringing_Offset
           (Arg (Args, 1), Arg (Args, 2), Arg (Args, 3), Arg (Args, 4), V, St);
         if not St.Ok then
            return False;
         end if;
         Values.Append (D (V));
         return True;
      end Run_Offset;

      --  The samples of an argument that holds a list.
      function Samples
        (Args : Fixture.Text_Vectors.Vector; I : Positive) return Real_Array
      is
         L : constant Fixture.Float_Vectors.Vector :=
           Fixture.List (Ada.Strings.Unbounded.To_String (Args (I)));
         R : Real_Array (1 .. Natural (L.Length));
      begin
         for K in R'Range loop
            R (K) := F (L (K));
         end loop;
         return R;
      end Samples;

      --  Run Fht with the arguments of a fixture row.
      procedure Transform_Row
        (A      : Real_Array;
         Mu     : Real;
         Dln    : Real;
         Offset : Real;
         Bias   : Real;
         Out_A  : out Real_Array;
         St     : out Outcome)
      is
         Len     : constant Tr.Length_Result := Tr.Fht_Scratch_Len (A'Length);
         Scratch : Complex_Array (1 .. Len.Count) := [others => Zero];
      begin
         Out_A := [others => 0.0];
         Tr.Fht (A, Mu, Dln, Offset, Bias, Out_A, Scratch, St);
      end Transform_Row;

      function Run_Fht
        (Args   : Fixture.Text_Vectors.Vector;
         Values : out Fixture.Float_Vectors.Vector) return Boolean
      is
         A  : constant Real_Array := Samples (Args, 5);
         R  : Real_Array (A'Range);
         St : Outcome;
      begin
         Transform_Row
           (A,
            Arg (Args, 1),
            Arg (Args, 3),
            Arg (Args, 4),
            Arg (Args, 2),
            R,
            St);
         if not St.Ok then
            return False;
         end if;
         for V of R loop
            Values.Append (D (V));
         end loop;
         return True;
      end Run_Fht;

      function Replay_Gamma is new Fixture.Replay (Run_Gamma);
      function Replay_Coefficients is new Fixture.Replay (Run_Coefficients);
      function Replay_Offset is new Fixture.Replay (Run_Offset);
      function Replay_Fht is new Fixture.Replay (Run_Fht);

      --  Every fixture row of the four modules, as the Rust replays.
      procedure Replay_Rows is
         Rep : Fixture.Report;
      begin
         Rep := Replay_Gamma (Tab, "ln_gamma", 64.0, Eps);
         Assert (Rep.Rows = 72 and then Rep.Failed.Is_Empty, "ln_gamma rows");
         Rep := Replay_Coefficients (Tab, "coefficients", 128.0, Eps);
         Assert
           (Rep.Rows = 36 and then Rep.Failed.Is_Empty, "coefficients rows");
         Rep := Replay_Offset (Tab, "low_ringing_offset", 128.0, Eps);
         Assert (Rep.Rows = 18 and then Rep.Failed.Is_Empty, "offset rows");
         Rep := Replay_Fht (Tab, "fht", 512.0, Eps);
         Assert (Rep.Rows = 18 and then Rep.Failed.Is_Empty, "fht rows");
      end Replay_Rows;

      --  The Gaussian pairs: the worst error on 0.1 < k < 5 has a bound.
      procedure Replay_Gaussian is
         Rows : constant Fixture.Fixture_Row_Vectors.Vector :=
           Fixture.Rows (Tab, "gaussian_pair");
      begin
         Assert (Natural (Rows.Length) = 2, "gaussian rows");
         for Row of Rows loop
            declare
               A      : constant Real_Array := Samples (Row.Args, 3);
               R      : Real_Array (A'Range);
               St     : Outcome;
               Dln    : constant Long_Float :=
                 Fixture.Parse_Float
                   (Ada.Strings.Unbounded.To_String (Row.Args (2)));
               Want   : constant Fixture.Float_Vectors.Vector :=
                 Fixture.List (Ada.Strings.Unbounded.To_String (Row.Value));
               Scale  : constant Long_Float :=
                 Fixture.Parse_Float
                   (Ada.Strings.Unbounded.To_String (Row.Scale));
               X      : Long_Float := -127.5 * Dln;
               Worst  : Long_Float := 0.0;
               Picked : Natural := 0;
            begin
               Transform_Row (A, Arg (Row.Args, 1), F (Dln), 0.0, 0.0, R, St);
               Assert (St.Ok, "gaussian transform");
               for V of R loop
                  declare
                     K : constant Long_Float :=
                       Ada.Numerics.Long_Elementary_Functions.Exp (X);
                  begin
                     X := X + Dln;
                     if K > 0.1 and then K < 5.0 then
                        Picked := Picked + 1;
                        Worst :=
                          Long_Float'Max (Worst, abs (D (V) - Want (Picked)));
                     end if;
                  end;
               end loop;
               Assert (Picked = Natural (Want.Length), "gaussian count");
               Assert (Worst <= (1.6E-6 + 8.0 * Eps) * Scale, "gaussian");
            end;
         end loop;
      end Replay_Gaussian;

      procedure Check_Gamma is
         A, B : Complex := Zero;
         St   : Outcome;
         Bad  : constant array (1 .. 5, 1 .. 2) of Long_Float :=
           [[0.0, 1.0],
            [-1.0, 0.0],
            [Fixture.Nan, 0.0],
            [1.0, Fixture.Nan],
            [2.0E6, 0.0]];
      begin
         G.Ln_Gamma ((F (1.25), F (3.5)), A, St);
         G.Ln_Gamma ((F (1.25), F (-3.5)), B, St);
         Assert (A.Re = B.Re and then A.Im = -B.Im, "the conjugate");
         for I in Bad'Range (1) loop
            G.Ln_Gamma ((F (Bad (I, 1)), F (Bad (I, 2))), A, St);
            Assert (Is_Named (St, Invalid_Input, "z"), "z rule" & I'Image);
         end loop;
      end Check_Gamma;

      --  Neighbours of a grid have the ratio exp (dln).
      procedure Check_Ratios (C, Dln : Long_Float; N : Natural) is
         R    : Real_Array (1 .. N) := [others => 0.0];
         St   : Outcome;
         Want : constant Long_Float :=
           Ada.Numerics.Long_Elementary_Functions.Exp (D (F (Dln)));
      begin
         Gr.Log_Grid (F (C), F (Dln), R, St);
         Assert (St.Ok, "grid ok");
         for J in 1 .. N - 1 loop
            Assert
              (abs (D (R (J + 1)) / D (R (J)) / Want - 1.0) <= 4.0 * Eps,
               "ratio n=" & Image (N));
         end loop;
         if N mod 2 = 1 then
            Assert
              (abs (D (R (N / 2 + 1)) / D (F (C)) - 1.0) <= 2.0 * Eps,
               "middle point");
         end if;
      end Check_Ratios;

      procedure Check_Grid is
         Sizes : constant array (1 .. 8) of Natural :=
           [1, 2, 3, 5, 8, 31, 100, 256];
         R     : Real_Array (1 .. 3) := [others => 1.0];
         Eight : Real_Array (1 .. 8) := [others => 0.0];
         Empty : Real_Array (1 .. 0);
         K     : Real := 0.0;
         St    : Outcome;
         Bad   : constant array (1 .. 4) of Long_Float :=
           [0.0, -1.0, Fixture.Nan, Fixture.Inf];
      begin
         for N of Sizes loop
            Check_Ratios (1.0, 0.01, N);
            Check_Ratios (0.37, 0.1, N);
            Check_Ratios (25.0, 0.1, N);
            Check_Ratios (1.0E-3, 0.05, N);
         end loop;
         Gr.Log_Grid (F (2.0), F (0.3), Eight, St);
         for J in 1 .. 4 loop
            Assert
              (abs (D (Eight (J)) * D (Eight (9 - J)) / 4.0 - 1.0) < 1.0E-5,
               "symmetric");
         end loop;
         for V of Bad loop
            Gr.Log_Grid (F (V), F (0.1), R, St);
            Assert (Is_Named (St, Invalid_Input, "center"), "center");
            Gr.Log_Grid (F (1.0), F (V), R, St);
            Assert (Is_Named (St, Invalid_Input, "dln"), "dln");
         end loop;
         Gr.Log_Grid (F (1.0), F (0.1), Empty, St);
         Assert (Is_Named (St, Length, "out"), "empty out");
         Gr.Log_Grid (F (1.0), F (800.0), R, St);
         Assert (Is_Named (St, Overflow, "log_grid"), "overflow");
         Assert (R = [1.0, 1.0, 1.0], "overflow leaves the buffer");
         Gr.Reciprocal_Center (F (2.0), F (0.75), K, St);
         Assert
           (abs (D (K)
                 * 2.0
                 / Ada.Numerics.Long_Elementary_Functions.Exp (0.75)
                 - 1.0)
            < 1.0E-5,
            "partner product");
         Gr.Reciprocal_Center (F (0.0), F (0.0), K, St);
         Assert (Is_Named (St, Invalid_Input, "center"), "rc center");
         Gr.Reciprocal_Center (F (1.0), F (Fixture.Nan), K, St);
         Assert (Is_Named (St, Invalid_Input, "offset"), "rc offset");
         Gr.Reciprocal_Center (F (1.0), F (1000.0), K, St);
         Assert (Is_Named (St, Overflow, "reciprocal_center"), "rc overflow");
      end Check_Grid;

      --  The error table of coefficients and low_ringing_offset.
      procedure Check_Coefficient_Errors is
         type Row is record
            Mu, Bias : Long_Float;
            N        : Natural;
            Dln      : Long_Float;
            Offset   : Long_Float;
            Name     : String (1 .. 6);
         end record;
         Nan  : constant Long_Float := Fixture.Nan;
         Rows : constant array (1 .. 14) of Row :=
           [(Nan, 0.0, 8, 0.2, 0.0, "mu    "),
            (Fixture.Inf, 0.0, 8, 0.2, 0.0, "mu    "),
            (0.0, Nan, 8, 0.2, 0.0, "bias  "),
            (0.0, 1.0, 8, 0.2, 0.0, "bias  "),
            (0.0, -1.0, 8, 0.2, 0.0, "bias  "),
            (-1.0, 0.0, 8, 0.2, 0.0, "bias  "),
            (0.0, 0.0, 0, 0.2, 0.0, "n     "),
            (0.0, 0.0, 8, 0.0, 0.0, "dln   "),
            (0.0, 0.0, 8, -0.2, 0.0, "dln   "),
            (0.0, 0.0, 8, Nan, 0.0, "dln   "),
            (0.0, 0.0, 8, Fixture.Inf, 0.0, "dln   "),
            (0.0, 0.0, 8, 2.2250738585072014E-308, 0.0, "dln   "),
            (0.0, 0.0, 8, 0.2, Nan, "offset"),
            (0.0, 0.0, 8, 0.2, Long_Float'Last, "offset")];
      begin
         for Item of Rows loop
            declare
               Name : constant String :=
                 (if Item.Name (Item.Name'Last) = ' '
                  then Ada.Strings.Fixed.Trim (Item.Name, Ada.Strings.Right)
                  else Item.Name);
               Buf  : Complex_Array (1 .. 5) := [others => (3.0, 4.0)];
               V    : Real := 0.0;
               St   : Outcome;
            begin
               Co.Coefficients
                 (F (Item.Mu),
                  F (Item.Bias),
                  Item.N,
                  F (Item.Dln),
                  F (Item.Offset),
                  Buf,
                  St);
               Assert (Is_Named (St, Invalid_Input, Name), "coef " & Name);
               Assert (Buf = [1 .. 5 => (3.0, 4.0)], "no write " & Name);
               if Name /= "n" then
                  Co.Low_Ringing_Offset
                    (F (Item.Mu),
                     F (Item.Bias),
                     F (Item.Dln),
                     F (Item.Offset),
                     V,
                     St);
                  Assert
                    (Is_Named
                       (St,
                        Invalid_Input,
                        (if Name = "offset" then "initial" else Name)),
                     "offset " & Name);
               end if;
            end;
         end loop;
      end Check_Coefficient_Errors;

      procedure Check_Coefficients is
         Short : Complex_Array (1 .. 4) := [others => Zero];
         One   : Complex_Array (1 .. 1) := [others => Zero];
         None  : Complex_Array (1 .. 0);
         St    : Outcome;
         Tail  : constant Complex := (F (7.0), F (9.0));
         Off   : Real := 0.0;
         Nine  : Complex_Array (1 .. 9) := [others => Zero];
         Props : constant array (1 .. 8) of Natural :=
           [1, 2, 3, 7, 16, 31, 64, 127];
      begin
         Check_Coefficient_Errors;
         Co.Coefficients (F (0.0), F (0.0), 8, F (0.2), F (0.0), Short, St);
         Assert (Is_Named (St, Length, "out"), "short out");
         Co.Coefficients
           (F (0.0), F (0.0), Natural'Last, F (0.2), F (0.0), None, St);
         Assert (Is_Named (St, Length, "out"), "huge n");
         --  A coefficient too large for Real: the Rust f64 and f32 cases.
         if Eps < 1.0E-10 then
            Co.Coefficients
              (F (1000.0), F (900.0), 1, F (0.25), F (0.0), One, St);
         else
            Co.Coefficients
              (F (100.0), F (50.0), 1, F (0.25), F (0.0), One, St);
         end if;
         Assert (Is_Named (St, Overflow, "coefficients"), "overflow");
         for N of Props loop
            declare
               Buf : Complex_Array (1 .. N / 2 + 2) := [others => Zero];
            begin
               Buf (N / 2 + 2) := Tail;
               Co.Coefficients
                 (F (0.5), F (0.0), N, F (0.2), F (0.3), Buf, St);
               Assert (St.Ok and then Buf (N / 2 + 2) = Tail, "tail");
               for Z of Buf (1 .. N / 2 + 1) loop
                  Assert
                    (abs (D (Ops.Hypot (Z.Re, Z.Im)) - 1.0) <= 8.0 * Eps,
                     "unit magnitude");
               end loop;
            end;
         end loop;
         Co.Low_Ringing_Offset (F (0.5), F (0.2), F (0.2), F (0.7), Off, St);
         Assert
           (St.Ok and then abs (D (Off) - 0.7) <= 0.1 + 16.0 * Eps, "near");
         Co.Coefficients (F (0.5), F (0.2), 16, F (0.2), Off, Nine, St);
         Assert (abs (D (Nine (9).Im)) <= 256.0 * Eps, "Nyquist is real");
      end Check_Coefficients;

      procedure Check_Round_Trips is
         Sizes  : constant array (1 .. 10) of Natural :=
           [1, 2, 3, 5, 7, 16, 31, 97, 127, 257];
         Biases : constant array (1 .. 3) of Long_Float := [-0.25, 0.0, 0.25];
         Mu     : constant Real := F (0.5);
         Dln    : constant Real := F (0.03125);
      begin
         for N of Sizes loop
            for Bv of Biases loop
               declare
                  Bias     : constant Real := F (Bv);
                  A        : Real_Array (1 .. N);
                  Phase    : Long_Float := 0.0;
                  Len      : constant Natural := Tr.Fht_Scratch_Len (N).Count;
                  Sentinel : constant Complex := (F (13.0), F (19.0));
                  Low      : Real := 0.0;
                  St       : Outcome;
               begin
                  for V of A loop
                     Phase := Phase + 0.37;
                     V :=
                       F (Ada.Numerics.Long_Elementary_Functions.Sin (Phase));
                  end loop;
                  Co.Low_Ringing_Offset (Mu, Bias, Dln, 0.0, Low, St);
                  Assert (St.Ok, "low ringing");
                  for Pass in 1 .. 2 loop
                     declare
                        Offset : constant Real :=
                          (if Pass = 1 then 0.0 else Low);
                        Out_A  : Real_Array (1 .. N + 1) :=
                          [others => F (17.0)];
                        Back   : Real_Array (1 .. N + 1) :=
                          [others => F (17.0)];
                        Work   : Complex_Array (1 .. Len + 1) :=
                          [others => Sentinel];
                     begin
                        Tr.Fht (A, Mu, Dln, Offset, Bias, Out_A, Work, St);
                        Assert (St.Ok, "fht");
                        Tr.Ifht
                          (Out_A (1 .. N),
                           Mu,
                           Dln,
                           Offset,
                           Bias,
                           Back,
                           Work,
                           St);
                        Assert (St.Ok, "ifht");
                        Assert
                          (Out_A (N + 1) = F (17.0)
                           and then Back (N + 1) = F (17.0)
                           and then Work (Len + 1) = Sentinel,
                           "extra items stay");
                        for J in A'Range loop
                           Assert
                             (abs (D (Back (J)) - D (A (J))) <= 4096.0 * Eps,
                              "round trip n=" & Image (N));
                        end loop;
                     end;
                  end loop;
               end;
            end loop;
         end loop;
      end Check_Round_Trips;

      --  One call of Fht or Ifht with 3 samples; the output is 7 at the end.
      function Call_Case
        (Inverse : Boolean; Mu, Dln, Offset, Bias : Long_Float) return Outcome
      is
         A       : constant Real_Array (1 .. 3) := [others => 1.0];
         Out_A   : Real_Array (1 .. 3) := [others => 7.0];
         Scratch : Complex_Array (1 .. Tr.Fht_Scratch_Len (3).Count) :=
           [others => Zero];
         St      : Outcome;
      begin
         if Inverse then
            Tr.Ifht
              (A, F (Mu), F (Dln), F (Offset), F (Bias), Out_A, Scratch, St);
         else
            Tr.Fht
              (A, F (Mu), F (Dln), F (Offset), F (Bias), Out_A, Scratch, St);
         end if;
         Assert (Out_A = [7.0, 7.0, 7.0] or else St.Ok, "error leaves out");
         return St;
      end Call_Case;

      procedure Check_Transform_Errors is
         Nan : constant Long_Float := Fixture.Nan;
      begin
         for Inverse in Boolean loop
            Assert
              (Is_Named
                 (Call_Case (Inverse, Nan, 0.25, 0.0, 0.0),
                  Invalid_Input,
                  "mu"),
               "mu");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, 0.0, 0.0, 0.0),
                  Invalid_Input,
                  "dln"),
               "dln 0");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, -1.0, 0.0, 0.0),
                  Invalid_Input,
                  "dln"),
               "dln -1");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, Nan, 0.0, 0.0),
                  Invalid_Input,
                  "dln"),
               "dln nan");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, 0.25, Fixture.Inf, 0.0),
                  Invalid_Input,
                  "offset"),
               "offset");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, 0.25, 0.0, Nan),
                  Invalid_Input,
                  "bias"),
               "bias nan");
            Assert
              (Is_Named
                 (Call_Case (Inverse, 0.0, 0.25, 0.0, 1.0),
                  Invalid_Input,
                  "bias"),
               "bias 1");
         end loop;
      end Check_Transform_Errors;

      procedure Check_Buffers is
         A     : constant Real_Array (1 .. 3) := [others => 1.0];
         Empty : constant Real_Array (1 .. 0) := [];
         Void  : Real_Array (1 .. 0);
         Bad   : constant Real_Array (1 .. 1) := [1 => F (Fixture.Nan)];
         Out_A : Real_Array (1 .. 3) := [others => 7.0];
         Out_B : Real_Array (1 .. 2) := [others => 7.0];
         One   : Real_Array (1 .. 1) := [others => 7.0];
         None  : Complex_Array (1 .. 0);
         Two   : Complex_Array (1 .. 2) := [others => Zero];
         St    : Outcome;
      begin
         Tr.Fht (Empty, 0.0, F (0.25), 0.0, 0.0, Void, None, St);
         Assert (Is_Named (St, Invalid_Input, "a"), "empty a");
         Tr.Ifht (Bad, 0.0, F (0.25), 0.0, 0.0, One, Two, St);
         Assert (Is_Named (St, Invalid_Input, "a"), "nan a");
         Tr.Fht (A, 0.0, F (0.25), 0.0, 0.0, Out_B, None, St);
         Assert (Is_Named (St, Length, "out"), "short out");
         Tr.Fht (A, 0.0, F (0.25), 0.0, 0.0, Out_A, None, St);
         Assert (Is_Named (St, Length, "scratch"), "short scratch");
         Assert
           (Out_A = [7.0, 7.0, 7.0] and then Out_B = [7.0, 7.0], "no write");
         Assert (Tr.Fht_Scratch_Len (8).Count = 13, "scratch len 8");
         Assert (not Tr.Fht_Scratch_Len (0).Present, "scratch len 0");
         Assert (Tr.Fht_Scratch_Len (3).Count = 21, "len 3");
         Assert (not Tr.Fht_Scratch_Len (Natural'Last).Present, "len max");
      end Check_Buffers;

   begin
      Replay_Rows;
      Replay_Gaussian;
      Check_Gamma;
      Check_Grid;
      Check_Coefficients;
      Check_Round_Trips;
      Check_Transform_Errors;
      Check_Buffers;
   end Check_Library;

   procedure Check_Library_Single is new Check_Library (Float, 2.0**(-23));
   procedure Check_Library_Double is new
     Check_Library (Long_Float, 2.0**(-52));

   procedure Test_Library_Single (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Library_Single;
   end Test_Library_Single;

   procedure Test_Library_Double (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Library_Double;
   end Test_Library_Double;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Library_Double'Access,
         "Gamma, grid, coefficient and transform replay in f64");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Library_Single'Access,
         "Gamma, grid, coefficient and transform replay in f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Fixture_Rows'Access,
         "Fixture row counts equal the Go reader");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Access, "A bad row names its line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Parse'Access, "Fixture numbers parse like the Go reader");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Float_Ops'Access, "Float helpers equal the Go helpers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Replay checks values against the limit");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "Constants equal the Rust value");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Fftlog");
   end Name;

end Ricemath_Fftlog_Tests;
