with Ricemath_Fftlog_Docs_Tests;
with Ricemath_Fftlog_Ports_Tests;
with Ricemath_Fftlog_Tests;

package body Ricemath_Fftlog_Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Ricemath_Fftlog_Tests.Test_Case;
   Ports  : aliased Ricemath_Fftlog_Ports_Tests.Test_Case;
   Docs   : aliased Ricemath_Fftlog_Docs_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Cases'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Ports'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Docs'Access);
      return Result'Access;
   end Suite;
end Ricemath_Fftlog_Suite;
