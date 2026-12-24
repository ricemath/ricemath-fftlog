with Ricemath_Fftlog.Gamma;

package body Ricemath_Fftlog.Coefficient with SPARK_Mode => Off is

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);
   package Cx64 is new Ricemath_Fftlog.Complex_Types (Long_Float);
   package Gamma64 is new Ricemath_Fftlog.Gamma (Long_Float, Cx64, Ops64);

   --  The constants of std::f64::consts, as Long_Float values.
   Pi  : constant Long_Float := 3.14159_26535_89793_23846_26433_83279_50288;
   Tau : constant Long_Float := 2.0 * Pi;
   Ln2 : constant Long_Float := 0.69314_71805_59945_30941_72321_21458_17656;

   --  A named input error.
   function Invalid (Name, Reason : String) return Outcome;

   --  The continuous logarithm of U (bias + i y).
   procedure Log_U
     (Up, Down, Bias, Y : Long_Float;
      Value             : out Cx64.Complex;
      Status            : out Outcome);

   --  Check the real parts of both gamma arguments.
   procedure Real_Parts
     (Mu, Bias : Long_Float;
      Up, Down : out Long_Float;
      Status   : out Outcome);

   --  Check the grid spacing.
   function Spacing (Dln : Long_Float) return Outcome;

   procedure Coefficients
     (Mu      : Real;
      Bias    : Real;
      N       : Natural;
      Dln     : Real;
      Offset  : Real;
      Out_Buf : in out Cx.Complex_Array;
      Status  : out Outcome)
   is
      Up, Down  : Long_Float;
      Required  : constant Natural := N / 2 + 1;
      Size      : constant Long_Float := Long_Float (N);
      Frequency : Long_Float;
      Max_Y     : Long_Float;
      Shift     : constant Long_Float := Ops.To_F64 (Offset);
      M         : Long_Float := 0.0;
   begin
      Real_Parts (Ops.To_F64 (Mu), Ops.To_F64 (Bias), Up, Down, Status);
      if not Status.Ok then
         return;
      end if;
      Status := Spacing (Ops.To_F64 (Dln));
      if not Status.Ok then
         return;
      end if;
      if N = 0 then
         Status := Invalid ("n", "must be above 0");
         return;
      end if;
      if Out_Buf'Length < Required then
         Status :=
           Failed
             ((Kind        => Length,
               Length_Name => To_Text ("out"),
               Expected    => Required,
               Found       => Out_Buf'Length));
         return;
      end if;
      Frequency := Tau / Ops.To_F64 (Dln);
      Max_Y := (Long_Float (N / 2) / Size) * Frequency;
      if not Ops64.Is_Finite (Max_Y) or else Max_Y / 2.0 > 1.0e6 then
         Status :=
           Invalid ("dln", "must give gamma imaginary parts of at most 1e6");
         return;
      end if;
      if not Ops64.Is_Finite (Shift)
        or else not Ops64.Is_Finite (Max_Y * Shift)
      then
         Status :=
           Invalid
             ("offset", "must be finite and give a finite phase product");
         return;
      end if;
      for I in Out_Buf'First .. Out_Buf'First + Required - 1 loop
         declare
            Y      : constant Long_Float := (M / Size) * Frequency;
            Value  : Cx64.Complex;
            Amp    : Long_Float;
            Phase  : Long_Float;
            Re, Im : Real;
         begin
            Log_U (Up, Down, Ops.To_F64 (Bias), Y, Value, Status);
            if not Status.Ok then
               return;
            end if;
            Amp := Ops64.Exp (Value.Re);
            Phase := Value.Im - Y * Shift;
            Re := Ops.From_F64 (Amp * Ops64.Cos (Phase));
            Im := Ops.From_F64 (Amp * Ops64.Sin (Phase));
            if not Ops.Is_Finite (Re) or else not Ops.Is_Finite (Im) then
               Status :=
                 Failed
                   ((Kind => Overflow, Function_Name => To_Text ("coefficients")));
               return;
            end if;
            Out_Buf (I) := (Re => Re, Im => Im);
            M := M + 1.0;
         end;
      end loop;
      Status := Success;
   end Coefficients;

   function Invalid (Name, Reason : String) return Outcome
   is (Failed
         ((Kind         => Invalid_Input,
           Input_Name   => To_Text (Name),
           Input_Reason => To_Text (Reason))));

   procedure Log_U
     (Up, Down, Bias, Y : Long_Float;
      Value             : out Cx64.Complex;
      Status            : out Outcome)
   is
      use type Cx64.Complex;
      Numerator   : Cx64.Complex := Cx64.Zero;
      Denominator : Cx64.Complex := Cx64.Zero;
   begin
      Value := Cx64.Zero;
      Gamma64.Ln_Gamma ((Re => Up, Im => Y / 2.0), Numerator, Status);
      if not Status.Ok then
         return;
      end if;
      Gamma64.Ln_Gamma ((Re => Down, Im => -Y / 2.0), Denominator, Status);
      if not Status.Ok then
         return;
      end if;
      Value :=
        (Re => Bias * Ln2 + Numerator.Re - Denominator.Re,
         Im => Y * Ln2 + Numerator.Im - Denominator.Im);
   end Log_U;

   procedure Low_Ringing_Offset
     (Mu      : Real;
      Bias    : Real;
      Dln     : Real;
      Initial : Real;
      Value   : in out Real;
      Status  : out Outcome)
   is
      Up, Down : Long_Float;
      D        : constant Long_Float := Ops.To_F64 (Dln);
      Y        : constant Long_Float := Pi / D;
      Start    : constant Long_Float := Ops.To_F64 (Initial);
      Phase    : Cx64.Complex;
      Result   : Real;
   begin
      Real_Parts (Ops.To_F64 (Mu), Ops.To_F64 (Bias), Up, Down, Status);
      if not Status.Ok then
         return;
      end if;
      Status := Spacing (D);
      if not Status.Ok then
         return;
      end if;
      if not Ops64.Is_Finite (Y) or else Y / 2.0 > 1.0e6 then
         Status :=
           Invalid ("dln", "must give gamma imaginary parts of at most 1e6");
         return;
      end if;
      if not Ops64.Is_Finite (Start) or else not Ops64.Is_Finite (Start / D)
      then
         Status :=
           Invalid
             ("initial", "must be finite and give a finite initial / dln");
         return;
      end if;
      Log_U (Up, Down, Ops.To_F64 (Bias), Y, Phase, Status);
      if not Status.Ok then
         return;
      end if;
      Result :=
        Ops.From_F64
          (Start + Ops64.Remainder (Phase.Im / Y - Start, D));
      if Ops.Is_Finite (Result) then
         Value := Result;
         Status := Success;
      else
         Status :=
           Failed
             ((Kind          => Overflow,
               Function_Name => To_Text ("low_ringing_offset")));
      end if;
   end Low_Ringing_Offset;

   procedure Real_Parts
     (Mu, Bias : Long_Float;
      Up, Down : out Long_Float;
      Status   : out Outcome) is
   begin
      Up := 0.0;
      Down := 0.0;
      if not Ops64.Is_Finite (Mu) then
         Status := Invalid ("mu", "must be finite");
         return;
      end if;
      Up := (Mu + 1.0 + Bias) / 2.0;
      Down := (Mu + 1.0 - Bias) / 2.0;
      if not (Ops64.Is_Finite (Bias)
              and then Up > 0.0
              and then Down > 0.0
              and then Up <= 1.0e6
              and then Down <= 1.0e6)
      then
         Status :=
           Invalid
             ("bias",
              "must be finite and give gamma real parts above 0 "
              & "and at most 1e6");
         return;
      end if;
      Status := Success;
   end Real_Parts;

   function Spacing (Dln : Long_Float) return Outcome is
   begin
      if not (Ops64.Is_Finite (Dln) and then Dln > 0.0) then
         return Invalid ("dln", "must be finite and above 0");
      end if;
      return Success;
   end Spacing;

end Ricemath_Fftlog.Coefficient;
