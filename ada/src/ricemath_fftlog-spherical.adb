package body Ricemath_Fftlog.Spherical
  with SPARK_Mode => Off
is

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);

   Half_Pi : constant Long_Float :=
     1.57079_63267_94896_61923_13216_91639_75144;

   function Log_Scale return Long_Float
   is (0.5 * Ops64.Ln (Half_Pi));

   function Order (L : Real) return Real
   is (Ops.From_F64 (Ops.To_F64 (L) + 0.5));

   procedure Spherical_Bessel
     (A       : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome) is
   begin
      Tr.Run
        (A,
         Order (L),
         Dln,
         Offset,
         Bias,
         Tilt,
         Log_Scale,
         Out_Buf,
         Scratch,
         False,
         Status);
   end Spherical_Bessel;

   procedure Ispherical_Bessel
     (A       : Cx.Real_Array;
      L       : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Cx.Real_Array;
      Scratch : in out Cx.Complex_Array;
      Status  : out Outcome) is
   begin
      Tr.Run
        (A,
         Order (L),
         Dln,
         Offset,
         Bias,
         Tilt,
         Log_Scale,
         Out_Buf,
         Scratch,
         True,
         Status);
   end Ispherical_Bessel;

end Ricemath_Fftlog.Spherical;
