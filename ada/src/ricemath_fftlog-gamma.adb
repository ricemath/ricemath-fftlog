package body Ricemath_Fftlog.Gamma
  with SPARK_Mode => Off
is

   use Cx;

   type Term is record
      Over  : Long_Float;
      Under : Long_Float;
   end record;

   --  B(2k) / (2k (2k - 1)) for k = 1 to 7: the coefficients of Stirling's
   --  series.
   Series_Terms : constant array (1 .. 7) of Term :=
     [(1.0, 12.0),
      (-1.0, 360.0),
      (1.0, 1260.0),
      (-1.0, 1680.0),
      (1.0, 1188.0),
      (-691.0, 360_360.0),
      (1.0, 156.0)];

   --  The principal logarithm of Z, which is not 0.
   function Ln (Z : Complex) return Complex;

   --  Stirling's series of 1 / z, for |z| >= 10.
   function Series (Z : Complex) return Complex;

   function Ln (Z : Complex) return Complex
   is (Re => Ops.Ln (Ops.Hypot (Z.Re, Z.Im)), Im => Ops.Atan2 (Z.Im, Z.Re));

   procedure Ln_Gamma
     (Z : Complex; Value : in out Complex; Status : out Outcome)
   is
      Most  : constant Real := Ops.From_F64 (1.0e6);
      Zc    : Complex := Z;
      Shift : Complex := Zero;
   begin
      if not (Z.Re > 0.0
              and then Z.Re <= Most
              and then Z.Im >= -Most
              and then Z.Im <= Most)
      then
         Status :=
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("z"),
               Input_Reason =>
                 To_Text
                   ("must have a real part above 0 "
                    & "and parts of at most 1e6 in size")));
         return;
      end if;
      while Ops.Hypot (Zc.Re, Zc.Im) < Ops.From_F64 (10.0) loop
         Shift := Shift + Ln (Zc);
         Zc.Re := Zc.Re + 1.0;
      end loop;
      declare
         Sum  : constant Complex := Series (Zc);
         Half : constant Real := Ops.From_F64 (0.5);
         Pad  : constant Real := Ops.From_F64 (0.918_938_533_204_672_8);
         Main : constant Complex :=
           (Re => Zc.Re - Half, Im => Zc.Im) * Ln (Zc) - Zc;
      begin
         Value := Main + Sum + (Re => Pad, Im => 0.0) - Shift;
      end;
      Status := Success;
   end Ln_Gamma;

   function Series (Z : Complex) return Complex is
      Square  : constant Real := Z.Re * Z.Re + Z.Im * Z.Im;
      Inverse : constant Complex :=
        (Re => Z.Re / Square, Im => -Z.Im / Square);
      Step    : constant Complex := Inverse * Inverse;
      Power   : Complex := Inverse;
      Sum     : Complex := Zero;
   begin
      for T of Series_Terms loop
         declare
            C : constant Real := Ops.From_F64 (T.Over / T.Under);
         begin
            Sum := Sum + (Re => Power.Re * C, Im => Power.Im * C);
         end;
         Power := Power * Step;
      end loop;
      return Sum;
   end Series;

end Ricemath_Fftlog.Gamma;
