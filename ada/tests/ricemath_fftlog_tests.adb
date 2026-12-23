with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases.Registration;
with Ricemath_Fftlog;  use Ricemath_Fftlog;
with Ricemath_Fftlog.Complex_Types;

package body Ricemath_Fftlog_Tests is

   package Single is new Ricemath_Fftlog.Complex_Types (Float);
   package Double is new Ricemath_Fftlog.Complex_Types (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The version of Cargo.toml.
      Assert (Version = "0.0.0", "Version differs from Cargo.toml");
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
      Assert
        (Error_Text (Failed) = "the writer reported an error", "Write");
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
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
