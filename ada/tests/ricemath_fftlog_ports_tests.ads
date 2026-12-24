with AUnit.Test_Cases;

--  Test code: ports of the Rust tests of mellin, ogata, spherical and
--  uncertainty. The fixture file has no row for these functions, so the
--  checks use the exact pairs and the direct sums of the Rust tests.

package Ricemath_Fftlog_Ports_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Ricemath_Fftlog_Ports_Tests;
