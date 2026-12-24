package body Ricemath_Fftlog.Mellin
  with SPARK_Mode => Off
is

   use Cx;

   package Ops64 is new Ricemath_Fftlog.Float_Ops (Long_Float);

   Pi : constant Long_Float := 3.14159_26535_89793_23846_26433_83279_50288;

   --  The input rule of Mellin: A is nonempty and finite.
   function Samples_Ok (A : Real_Array) return Boolean;

   function Size_Float (N : Natural) return Long_Float;

   --  The input rule of Inverse_Mellin: M is nonempty and finite.
   function Spectrum_Ok (M : Complex_Array) return Boolean;

   --  Weight the samples into the real parts of Data.
   procedure Weigh_Samples
     (A      : Real_Array;
      Dln    : Real;
      C      : Real;
      Data   : in out Complex_Array;
      Status : out Outcome);

   procedure Inverse_Mellin
     (M       : Complex_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Real_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome)
   is
      N      : constant Natural := M'Length;
      Ok     : Boolean;
      Needed : Natural;
   begin
      if not Spectrum_Ok (M) then
         Status :=
           Tr.Invalid ("m", "must be nonempty and contain finite values");
         return;
      end if;
      Status := Tr.Length_Check ("out", Out_Buf'Length, N);
      if not Status.Ok then
         return;
      end if;
      Prepare (N, Dln, C, Scratch, Status);
      if not Status.Ok then
         return;
      end if;
      Needed := Scratch_Len (N).Count;
      declare
         Data   : Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + N - 1);
         Work   : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + Needed - 1);
         Size   : constant Long_Float := Size_Float (N);
         Center : constant Long_Float := (Size - 1.0) / 2.0;
         Scale  : constant Long_Float := 1.0 / (Size * Ops.To_F64 (Dln));
         Index  : Long_Float := 0.0;
         G      : Real;
      begin
         for I in 0 .. N - 1 loop
            Data (Data'First + I) :=
              M (M'First + I) * Phase (Signed_Index (I, N), Size, 1.0);
         end loop;
         Tr.Transform (Data, Work, False, Ok);
         if not Ok then
            Status := Tr.Overflow;
            return;
         end if;
         for J in 0 .. N - 1 loop
            declare
               U : constant Long_Float := (Index - Center) * Ops.To_F64 (Dln);
            begin
               G :=
                 Ops.From_F64 (Ops.To_F64 (Data (Data'First + J).Re) * Scale);
               Tr.Weighted
                 (G, -Ops.To_F64 (C) * U, Out_Buf (Out_Buf'First + J), Status);
               if not Status.Ok then
                  return;
               end if;
               Index := Index + 1.0;
            end;
         end loop;
      end;
      Status := Success;
   end Inverse_Mellin;

   procedure Mellin
     (A       : Real_Array;
      Dln     : Real;
      C       : Real;
      Out_Buf : in out Complex_Array;
      Scratch : in out Complex_Array;
      Status  : out Outcome)
   is
      N      : constant Natural := A'Length;
      Ok     : Boolean;
      Needed : Natural;
   begin
      if not Samples_Ok (A) then
         Status :=
           Tr.Invalid ("a", "must be nonempty and contain finite values");
         return;
      end if;
      Status := Tr.Length_Check ("out", Out_Buf'Length, N);
      if not Status.Ok then
         return;
      end if;
      Prepare (N, Dln, C, Scratch, Status);
      if not Status.Ok then
         return;
      end if;
      Needed := Scratch_Len (N).Count;
      declare
         Data  : Complex_Array renames
           Out_Buf (Out_Buf'First .. Out_Buf'First + N - 1);
         Work  : Complex_Array renames
           Scratch (Scratch'First + N .. Scratch'First + Needed - 1);
         Size  : constant Long_Float := Size_Float (N);
         Scale : constant Long_Float := Size * Ops.To_F64 (Dln);
      begin
         Weigh_Samples (A, Dln, C, Data, Status);
         if not Status.Ok then
            return;
         end if;
         Tr.Transform (Data, Work, True, Ok);
         if not Ok then
            Status := Tr.Overflow;
            return;
         end if;
         for M in 0 .. N - 1 loop
            declare
               V       : Complex renames Data (Data'First + M);
               Rotated : constant Complex :=
                 V * Phase (Signed_Index (M, N), Size, -1.0);
               Re      : constant Real :=
                 Ops.From_F64 (Ops.To_F64 (Rotated.Re) * Scale);
               Im      : constant Real :=
                 Ops.From_F64 (Ops.To_F64 (Rotated.Im) * Scale);
            begin
               if not (Ops.Is_Finite (Re) and then Ops.Is_Finite (Im)) then
                  Status := Tr.Overflow;
                  return;
               end if;
               V := (Re => Re, Im => Im);
            end;
         end loop;
      end;
      Status := Success;
   end Mellin;

   function Phase (M, N, Sign : Long_Float) return Complex is
      Turns : constant Long_Float := Ops64.Remainder (M * (N - 1.0) / N, 2.0);
      Angle : constant Long_Float := Sign * Pi * Turns;
   begin
      return
        (Re => Ops.From_F64 (Ops64.Cos (Angle)),
         Im => Ops.From_F64 (Ops64.Sin (Angle)));
   end Phase;

   procedure Prepare
     (Samples : Natural;
      Dln     : Real;
      C       : Real;
      Scratch : Complex_Array;
      Status  : out Outcome)
   is
      Needed : constant Tr.Length_Result := Scratch_Len (Samples);
   begin
      if not (Ops.Is_Finite (Dln) and then Dln > 0.0) then
         Status := Tr.Invalid ("dln", "must be finite and positive");
      elsif not Ops.Is_Finite (C) then
         Status := Tr.Invalid ("c", "must be finite");
      elsif not Needed.Present then
         Status := Tr.Overflow;
      else
         Status := Tr.Length_Check ("scratch", Scratch'Length, Needed.Count);
      end if;
   end Prepare;

   --  The input rule of Mellin: A is nonempty and finite.
   function Samples_Ok (A : Real_Array) return Boolean is
   begin
      if A'Length = 0 then
         return False;
      end if;
      for V of A loop
         if not Ops.Is_Finite (V) then
            return False;
         end if;
      end loop;
      return True;
   end Samples_Ok;

   function Scratch_Len (N : Natural) return Tr.Length_Result is
      Work : constant Tr.Length_Result := Tr.Work_Length (N);
   begin
      if not Work.Present or else Work.Count > Natural'Last - N then
         return (Present => False);
      end if;
      return (Present => True, Count => N + Work.Count);
   end Scratch_Len;

   function Signed_Index (M, N : Natural) return Long_Float
   is (if M > N / 2 then -Size_Float (N - M) else Size_Float (M));

   function Size_Float (N : Natural) return Long_Float
   is (Long_Float (N));

   --  The input rule of Inverse_Mellin: M is nonempty and finite.
   function Spectrum_Ok (M : Complex_Array) return Boolean is
   begin
      if M'Length = 0 then
         return False;
      end if;
      for V of M loop
         if not (Ops.Is_Finite (V.Re) and then Ops.Is_Finite (V.Im)) then
            return False;
         end if;
      end loop;
      return True;
   end Spectrum_Ok;

   --  Weight the samples into the real parts of Data.
   procedure Weigh_Samples
     (A      : Real_Array;
      Dln    : Real;
      C      : Real;
      Data   : in out Complex_Array;
      Status : out Outcome)
   is
      N      : constant Natural := A'Length;
      Size   : constant Long_Float := Size_Float (N);
      Center : constant Long_Float := (Size - 1.0) / 2.0;
      Index  : Long_Float := 0.0;
      W      : Real;
   begin
      Status := Success;
      for J in 0 .. N - 1 loop
         declare
            U : constant Long_Float := (Index - Center) * Ops.To_F64 (Dln);
         begin
            Tr.Weighted (A (A'First + J), Ops.To_F64 (C) * U, W, Status);
            if not Status.Ok then
               return;
            end if;
            Data (Data'First + J) := (Re => W, Im => 0.0);
            Index := Index + 1.0;
         end;
      end loop;
   end Weigh_Samples;

end Ricemath_Fftlog.Mellin;
