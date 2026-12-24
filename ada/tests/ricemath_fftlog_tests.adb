with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Fftlog;  use Ricemath_Fftlog;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Fixture;
with Ricemath_Fftlog.Float_Ops;
with Ada.Exceptions;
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
        (To_String (To_Text (Version)) = "0.0.0",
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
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
