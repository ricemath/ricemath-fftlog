package body Ricemath_Fftlog.Grid with SPARK_Mode => Off is

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);

   --  A named input error.
   function Invalid (Name, Reason : String) return Outcome;

   --  The overflow error of a function.
   function Overflow (Name : String) return Outcome;

   --  The grid point at position X (in steps from the middle), rounded once
   --  to Real. Ok is false when it is not finite and positive.
   procedure Point
     (Center, Step, X : Long_Float; V : out Real; Ok : out Boolean);

   function Invalid (Name, Reason : String) return Outcome
   is (Failed
         ((Kind         => Invalid_Input,
           Input_Name   => To_Text (Name),
           Input_Reason => To_Text (Reason))));

   procedure Log_Grid
     (Center : Real;
      Dln    : Real;
      Points : in out Cx.Real_Array;
      Status : out Outcome)
   is
      C    : constant Long_Float := Ops.To_F64 (Center);
      Step : constant Long_Float := Ops.To_F64 (Dln);
      Half : Long_Float;
      X    : Long_Float;
      V    : Real := 0.0;
      Ok   : Boolean;
   begin
      if not (Ops.Is_Finite (Center) and then Center > 0.0) then
         Status := Invalid ("center", "must be finite and positive");
         return;
      end if;
      if not (Ops.Is_Finite (Dln) and then Dln > 0.0) then
         Status := Invalid ("dln", "must be finite and positive");
         return;
      end if;
      if Points'Length = 0 then
         Status :=
           Failed
             ((Kind        => Length,
               Length_Name => To_Text ("out"),
               Expected    => 1,
               Found       => 0));
         return;
      end if;
      Half := (Long_Float (Points'Length) - 1.0) / 2.0;
      --  The grid is monotone: when both ends fit, all points fit.
      Point (C, Step, -Half, V, Ok);
      if Ok then
         Point (C, Step, Half, V, Ok);
      end if;
      if not Ok then
         Status := Overflow ("log_grid");
         return;
      end if;
      X := -Half;
      for I in Points'Range loop
         Point (C, Step, X, Points (I), Ok);
         if not Ok then
            Status := Overflow ("log_grid");
            return;
         end if;
         X := X + 1.0;
      end loop;
      Status := Success;
   end Log_Grid;

   function Overflow (Name : String) return Outcome
   is (Failed ((Kind => Overflow, Function_Name => To_Text (Name))));

   procedure Point
     (Center, Step, X : Long_Float; V : out Real; Ok : out Boolean)
   is
      --  Split X * Step into a rounded part and its exact error, so that a
      --  large exponent does not lose digits.
      Hi : constant Long_Float := X * Step;
      Lo : constant Long_Float := Ops64.Product_Error (X, Step, Hi);
   begin
      V := Ops.From_F64 (Center * Ops64.Exp (Hi) * (1.0 + Lo));
      Ok := Ops.Is_Finite (V) and then V > 0.0;
   end Point;

   procedure Reciprocal_Center
     (Center : Real;
      Offset : Real;
      Value  : in out Real;
      Status : out Outcome)
   is
      V : Real;
   begin
      if not (Ops.Is_Finite (Center) and then Center > 0.0) then
         Status := Invalid ("center", "must be finite and positive");
         return;
      end if;
      if not Ops.Is_Finite (Offset) then
         Status := Invalid ("offset", "must be finite");
         return;
      end if;
      V :=
        Ops.From_F64
          (Ops64.Exp (Ops.To_F64 (Offset) - Ops64.Ln (Ops.To_F64 (Center))));
      if Ops.Is_Finite (V) and then V > 0.0 then
         Value := V;
         Status := Success;
      else
         Status := Overflow ("reciprocal_center");
      end if;
   end Reciprocal_Center;

end Ricemath_Fftlog.Grid;
