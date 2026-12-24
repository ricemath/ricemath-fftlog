with Ricemath_Fftlog.Coefficient;

package body Ricemath_Fftlog.Transform with SPARK_Mode => Off is

   use Cx;

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);
   package Coef is new Ricemath_Fftlog.Coefficient (Real, Cx, Ops);

   type Word is mod 2**32;

   Pi  : constant Long_Float := 3.14159_26535_89793_23846_26433_83279_50288;
   Tau : constant Long_Float := 2.0 * Pi;

   Twiddles : constant := 64;

   --  The numbers of one transform call that do not change.
   type Plan is record
      Center    : Long_Float;
      Spacing   : Long_Float;
      Shift     : Long_Float;
      Q         : Long_Float;
      Log_Scale : Long_Float;
      Inverse   : Boolean;
   end record;

   --  The Bluestein convolution of Data, for any length.
   procedure Bluestein
     (Data : in out Complex_Array;
      Work : in out Complex_Array;
      Ok   : out Boolean);

   --  The unit complex number with the angle A.
   function Cis (A : Long_Float) return Complex;

   --  The input rule: A is nonempty and finite.
   function Check_Input (A : Real_Array) return Outcome;

   --  A named input error.
   function Invalid (Name, Reason : String) return Outcome;

   --  True when N is a power of two.
   function Is_Power_Of_Two (N : Natural) return Boolean;

   --  A slice length check, as the length function of the Rust module.
   function Length_Check
     (Name : String; Found, Expected : Natural) return Outcome;

   --  Multiply the spectrum by the coefficients, or divide for Inverse.
   procedure Multiply
     (Data : in out Complex_Array;
      C    : Complex_Array;
      P    : Plan);

   --  The overflow error of the transform.
   function Overflow return Outcome;

   --  The radix two transform of Data. The inverse one scales by 1 / n.
   procedure Radix
     (Data : in out Complex_Array; Inverse : Boolean; Ok : out Boolean);

   --  The Fourier transform of Data, for any length.
   procedure Transform
     (Data    : in out Complex_Array;
      Work    : in out Complex_Array;
      Inverse : Boolean;
      Ok      : out Boolean);

   --  Swap the items of Data end for end.
   procedure Reverse_Items (Data : in out Complex_Array);

   --  The weight exp (Exponent) applied to Value in Long_Float.
   procedure Weighted
     (Value    : Real;
      Exponent : Long_Float;
      Result   : out Real;
      Status   : out Outcome);

   --  Weight the input samples into the real parts of Data.
   procedure Weigh_Input
     (A      : Real_Array;
      Data   : in out Complex_Array;
      P      : Plan;
      Status : out Outcome);

   --  Weight the real parts of Data after the transform.
   procedure Weigh_Output
     (Data   : in out Complex_Array;
      P      : Plan;
      Status : out Outcome);

   --  The smallest power of two at least M, or 0 when it is above Limit.
   function Work_Length (N : Natural) return Length_Result;

   procedure Bluestein
     (Data : in out Complex_Array;
      Work : in out Complex_Array;
      Ok   : out Boolean)
   is
      N      : constant Natural := Data'Length;
      Needed : constant Length_Result := Work_Length (N);
      Size   : constant Long_Float := Long_Float (N);
      Index  : Long_Float := 0.0;
   begin
      Ok := False;
      if not Needed.Present or else Needed.Count > Work'Length then
         return;
      end if;
      declare
         M : constant Natural := Needed.Count / 2;
         A : Complex_Array renames
           Work (Work'First .. Work'First + M - 1);
         B : Complex_Array renames
           Work (Work'First + M .. Work'First + 2 * M - 1);
      begin
         A := [others => Zero];
         B := [others => Zero];
         for J in 0 .. N - 1 loop
            declare
               Angle : constant Long_Float :=
                 Pi * Ops64.Remainder (Index * Index, 2.0 * Size) / Size;
               Chirp : constant Complex := Cis (Angle);
            begin
               A (A'First + J) :=
                 Data (Data'First + J) * (Re => Chirp.Re, Im => -Chirp.Im);
               B (B'First + J) := Chirp;
               if J /= 0 then
                  B (B'First + M - J) := Chirp;
               end if;
               Index := Index + 1.0;
            end;
         end loop;
         Radix (A, False, Ok);
         Radix (B, False, Ok);
         for J in A'Range loop
            A (J) := A (J) * B (J - A'First + B'First);
         end loop;
         Radix (A, True, Ok);
         Index := 0.0;
         for J in 0 .. N - 1 loop
            declare
               Angle : constant Long_Float :=
                 -Pi * Ops64.Remainder (Index * Index, 2.0 * Size) / Size;
            begin
               Data (Data'First + J) := A (A'First + J) * Cis (Angle);
               Index := Index + 1.0;
            end;
         end loop;
      end;
      Ok := True;
   end Bluestein;

   function Check_Input (A : Real_Array) return Outcome is
   begin
      if A'Length = 0 then
         return Invalid ("a", "must be nonempty and contain finite values");
      end if;
      for V of A loop
         if not Ops.Is_Finite (V) then
            return
              Invalid ("a", "must be nonempty and contain finite values");
         end if;
      end loop;
      return Success;
   end Check_Input;

   function Cis (A : Long_Float) return Complex
   is (Re => Ops.From_F64 (Ops64.Cos (A)),
       Im => Ops.From_F64 (Ops64.Sin (A)));

   procedure Fht
     (A       : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Run (A, Mu, Dln, Offset, Bias, 0.0, 0.0, Out_Buf, Scratch, False, Status);
   end Fht;

   function Fht_Scratch_Len (N : Natural) return Length_Result is
      Work  : constant Length_Result := Work_Length (N);
      Total : Long_Long_Integer;
   begin
      if not Work.Present then
         return (Present => False);
      end if;
      Total :=
        Long_Long_Integer (N)
        + Long_Long_Integer (N / 2 + 1)
        + Long_Long_Integer (Work.Count);
      if Total > Long_Long_Integer (Natural'Last) then
         return (Present => False);
      end if;
      return (Present => True, Count => Natural (Total));
   end Fht_Scratch_Len;

   procedure Ifht
     (A       : Real_Array;
      Mu      : Real;
      Dln     : Real;
      Offset  : Real;
      Bias    : Real;
      Out_Buf : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome) is
   begin
      Run (A, Mu, Dln, Offset, Bias, 0.0, 0.0, Out_Buf, Scratch, True, Status);
   end Ifht;

   function Invalid (Name, Reason : String) return Outcome
   is (Failed
         ((Kind         => Invalid_Input,
           Input_Name   => To_Text (Name),
           Input_Reason => To_Text (Reason))));

   function Is_Power_Of_Two (N : Natural) return Boolean is
      P : Long_Long_Integer := 1;
   begin
      while P < Long_Long_Integer (N) loop
         P := P * 2;
      end loop;
      return N > 0 and then P = Long_Long_Integer (N);
   end Is_Power_Of_Two;

   function Length_Check
     (Name : String; Found, Expected : Natural) return Outcome is
   begin
      if Found < Expected then
         return
           Failed
             ((Kind        => Length,
               Length_Name => To_Text (Name),
               Expected    => Expected,
               Found       => Found));
      end if;
      return Success;
   end Length_Check;

   procedure Multiply
     (Data : in out Complex_Array;
      C    : Complex_Array;
      P    : Plan)
   is
      N : constant Natural := Data'Length;
   begin
      for J in 0 .. N - 1 loop
         declare
            Frequency   : constant Natural := (if J <= N / 2 then J else N - J);
            Coefficient : Complex := C (C'First + Frequency);
            V           : Complex renames Data (Data'First + J);
         begin
            if J > N / 2 then
               Coefficient.Im := -Coefficient.Im;
            end if;
            if P.Inverse then
               --  Scale before division so that a squared coefficient
               --  cannot overflow.
               declare
                  Amp : constant Real :=
                    Ops.Hypot (Coefficient.Re, Coefficient.Im);
                  Re  : constant Real := Coefficient.Re / Amp;
                  Im  : constant Real := Coefficient.Im / Amp;
               begin
                  V :=
                    (Re => (V.Re * Re + V.Im * Im) / Amp,
                     Im => (V.Im * Re - V.Re * Im) / Amp);
               end;
            else
               V := V * Coefficient;
            end if;
         end;
      end loop;
   end Multiply;

   function Overflow return Outcome
   is (Failed ((Kind => Overflow, Function_Name => To_Text ("fht/ifht"))));

   procedure Radix
     (Data : in out Complex_Array; Inverse : Boolean; Ok : out Boolean)
   is
      N     : constant Natural := Data'Length;
      F     : constant Natural := Data'First;
      J     : Word := 0;
      Bit   : Word;
      Width : Natural := 2;
   begin
      Ok := False;
      if not Is_Power_Of_Two (N) then
         return;
      end if;
      for I in 1 .. N - 1 loop
         Bit := Word (N / 2);
         while (J and Bit) /= 0 loop
            J := J xor Bit;
            Bit := Bit / 2;
         end loop;
         J := J xor Bit;
         if I < Natural (J) then
            declare
               Saved : constant Complex := Data (F + I);
            begin
               Data (F + I) := Data (F + Natural (J));
               Data (F + Natural (J)) := Saved;
            end;
         end if;
      end loop;
      while Width <= N loop
         declare
            Half  : constant Natural := Width / 2;
            Step  : constant Long_Float :=
              (if Inverse then Tau else -Tau) / Long_Float (Width);
            First : Natural := 0;
         begin
            --  Each pass computes up to Twiddles unit complex numbers, then
            --  applies them to every block of this width.
            while First < Half loop
               declare
                  Count   : constant Natural :=
                    Natural'Min (Half - First, Twiddles);
                  Twiddle : array (0 .. Twiddles - 1) of Complex :=
                    [others => Zero];
                  Base    : Natural := 0;
               begin
                  for K in 0 .. Count - 1 loop
                     Twiddle (K) := Cis (Step * Long_Float (First + K));
                  end loop;
                  while Base + Width <= N loop
                     for K in 0 .. Count - 1 loop
                        declare
                           L : Complex renames Data (F + Base + First + K);
                           R : Complex renames
                             Data (F + Base + Half + First + K);
                           V : constant Complex := R * Twiddle (K);
                           U : constant Complex := L;
                        begin
                           L := U + V;
                           R := U - V;
                        end;
                     end loop;
                     Base := Base + Width;
                  end loop;
                  First := First + Count;
               end;
            end loop;
         end;
         exit when Width >= N;
         Width := Width * 2;
      end loop;
      if Inverse then
         declare
            Scale : constant Real := Ops.From_F64 (1.0 / Long_Float (N));
         begin
            for V of Data loop
               V.Re := V.Re * Scale;
               V.Im := V.Im * Scale;
            end loop;
         end;
      end if;
      Ok := True;
   end Radix;

   procedure Reverse_Items (Data : in out Complex_Array) is
   begin
      for I in 0 .. Data'Length / 2 - 1 loop
         declare
            L : Complex renames Data (Data'First + I);
            R : Complex renames Data (Data'Last - I);
            S : constant Complex := L;
         begin
            L := R;
            R := S;
         end;
      end loop;
   end Reverse_Items;

   procedure Run
     (A          : Real_Array;
      Mu         : Real;
      Dln        : Real;
      Offset     : Real;
      Bias       : Real;
      Tilt       : Long_Float;
      Log_Scale  : Long_Float;
      Out_Buf    : in out Real_Array;
      Scratch    : in out Complex_Array;
      Inverse    : Boolean;
      Status     : out Outcome)
   is
      N      : constant Natural := A'Length;
      Needed : constant Length_Result := Fht_Scratch_Len (N);
      Ok     : Boolean;
   begin
      Status := Check_Input (A);
      if not Status.Ok then
         return;
      end if;
      Status := Length_Check ("out", Out_Buf'Length, N);
      if not Status.Ok then
         return;
      end if;
      if not Needed.Present then
         Status := Overflow;
         return;
      end if;
      Status := Length_Check ("scratch", Scratch'Length, Needed.Count);
      if not Status.Ok then
         return;
      end if;
      declare
         F    : constant Natural := Scratch'First;
         Half : constant Natural := N / 2 + 1;
         C    : Complex_Array renames Scratch (F .. F + Half - 1);
         Data : Complex_Array renames Scratch (F + Half .. F + Half + N - 1);
         Work : Complex_Array renames
           Scratch (F + Half + N .. F + Needed.Count - 1);
         P    : constant Plan :=
           (Center    => (Long_Float (N) - 1.0) / 2.0,
            Spacing   => Ops.To_F64 (Dln),
            Shift     => Ops.To_F64 (Offset),
            Q         => Ops.To_F64 (Bias) + Tilt,
            Log_Scale => Log_Scale,
            Inverse   => Inverse);
      begin
         Coef.Coefficients (Mu, Bias, N, Dln, Offset, C, Status);
         if not Status.Ok then
            return;
         end if;
         if N mod 2 = 0 then
            C (C'Last).Im := 0.0;
         end if;
         if Inverse then
            for V of C loop
               if V.Re = 0.0 and then V.Im = 0.0 then
                  Status :=
                    Invalid ("offset", "must give nonzero inverse coefficients");
                  return;
               end if;
            end loop;
         end if;
         Weigh_Input (A, Data, P, Status);
         if not Status.Ok then
            return;
         end if;
         if Inverse then
            Reverse_Items (Data);
         end if;
         Transform (Data, Work, False, Ok);
         if not Ok then
            Status := Overflow;
            return;
         end if;
         Multiply (Data, C, P);
         Transform (Data, Work, True, Ok);
         if not Ok then
            Status := Overflow;
            return;
         end if;
         if not Inverse then
            Reverse_Items (Data);
         end if;
         Weigh_Output (Data, P, Status);
         if not Status.Ok then
            return;
         end if;
         for I in 0 .. N - 1 loop
            Out_Buf (Out_Buf'First + I) := Data (Data'First + I).Re;
         end loop;
      end;
      Status := Success;
   end Run;

   procedure Transform
     (Data    : in out Complex_Array;
      Work    : in out Complex_Array;
      Inverse : Boolean;
      Ok      : out Boolean) is
   begin
      if Is_Power_Of_Two (Data'Length) then
         Radix (Data, Inverse, Ok);
         return;
      end if;
      if Inverse then
         for V of Data loop
            V.Im := -V.Im;
         end loop;
      end if;
      Bluestein (Data, Work, Ok);
      if Ok and then Inverse then
         declare
            Scale : constant Real :=
              Ops.From_F64 (1.0 / Long_Float (Data'Length));
         begin
            for V of Data loop
               V.Re := V.Re * Scale;
               V.Im := -V.Im * Scale;
            end loop;
         end;
      end if;
   end Transform;

   procedure Weigh_Input
     (A      : Real_Array;
      Data   : in out Complex_Array;
      P      : Plan;
      Status : out Outcome)
   is
      Index : Long_Float := 0.0;
   begin
      for I in 0 .. A'Length - 1 loop
         declare
            X        : constant Long_Float := (Index - P.Center) * P.Spacing;
            Exponent : constant Long_Float :=
              (if P.Inverse then P.Q * (X + P.Shift) - P.Log_Scale
               else -P.Q * X);
            W        : Real;
         begin
            Weighted (A (A'First + I), Exponent, W, Status);
            if not Status.Ok then
               return;
            end if;
            Data (Data'First + I) := (Re => W, Im => 0.0);
            Index := Index + 1.0;
         end;
      end loop;
      Status := Success;
   end Weigh_Input;

   procedure Weigh_Output
     (Data   : in out Complex_Array;
      P      : Plan;
      Status : out Outcome)
   is
      Index : Long_Float := 0.0;
   begin
      for I in 0 .. Data'Length - 1 loop
         declare
            X        : constant Long_Float := (Index - P.Center) * P.Spacing;
            Exponent : constant Long_Float :=
              (if P.Inverse then P.Q * X
               else -P.Q * (X + P.Shift) + P.Log_Scale);
         begin
            Weighted
              (Data (Data'First + I).Re,
               Exponent,
               Data (Data'First + I).Re,
               Status);
            if not Status.Ok then
               return;
            end if;
            Index := Index + 1.0;
         end;
      end loop;
      Status := Success;
   end Weigh_Output;

   procedure Weighted
     (Value    : Real;
      Exponent : Long_Float;
      Result   : out Real;
      Status   : out Outcome)
   is
      Weight : constant Long_Float := Ops64.Exp (Exponent);
   begin
      Result := 0.0;
      if not Ops64.Is_Finite (Weight) then
         Status := Invalid ("bias", "must give finite weights");
         return;
      end if;
      Result := Ops.From_F64 (Ops.To_F64 (Value) * Weight);
      if Ops.Is_Finite (Result) then
         Status := Success;
      else
         Status := Overflow;
      end if;
   end Weighted;

   function Work_Length (N : Natural) return Length_Result is
      Need : constant Long_Long_Integer := 2 * Long_Long_Integer (N) - 1;
      P    : Long_Long_Integer := 1;
   begin
      if N = 0 then
         return (Present => False);
      elsif Is_Power_Of_Two (N) then
         return (Present => True, Count => 0);
      end if;
      while P < Need loop
         P := P * 2;
      end loop;
      if P * 2 > Long_Long_Integer (Natural'Last) then
         return (Present => False);
      end if;
      return (Present => True, Count => Natural (P * 2));
   end Work_Length;

end Ricemath_Fftlog.Transform;
