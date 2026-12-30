with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Fftlog.Ogata
  with SPARK_Mode => Off
is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Ada.Numerics.Pi;

   --  The Hankel asymptotic series of J_n for a large X.
   function Asymptotic (N : Natural; X : Long_Float) return Long_Float;

   --  The argument check of Hankel_Ogata, in the order of the Rust function.
   function Check
     (Nu : Integer; K : Long_Float; N : Natural; H : Long_Float)
      return Outcome;

   function Is_Finite (X : Long_Float) return Boolean;

   --  The first zero of J_nu above Start, found from a point after the
   --  previous zero. Found is False when there is none within 16 steps.
   procedure Next_Zero
     (Nu    : Natural;
      Start : Long_Float;
      Zero  : out Long_Float;
      Found : out Boolean);

   --  The map psi(t) = t tanh ((pi / 2) sinh t) and its derivative.
   procedure Psi (T : Long_Float; Value, Slope : out Long_Float);

   --  The power series of J_n for a small X.
   function Series (N : Natural; X : Long_Float) return Long_Float;

   --  The trapezoid rule on the period of the integral of Bessel.
   function Trapezoid (N : Natural; X : Long_Float) return Long_Float;

   --  The weight w = Y_nu(j) / J_(nu+1)(j) at the zero J of J_nu.
   function Weight (Nu : Natural; J : Long_Float) return Long_Float;

   --  The Hankel asymptotic series of J_n for a large X.
   function Asymptotic (N : Natural; X : Long_Float) return Long_Float is
      Mu    : constant Long_Float := 4.0 * Long_Float (N) * Long_Float (N);
      Term  : Long_Float := 1.0;
      Prev  : Long_Float := 1.0;
      P     : Long_Float := 1.0;
      Q     : Long_Float := 0.0;
      Odd   : constant Long_Float := 2.0;
      Angle : Long_Float;
   begin
      for K in 1 .. 60 loop
         Term :=
           Term
           * (Mu - (2.0 * Long_Float (K) - 1.0)**2)
           / (Long_Float (K) * 8.0 * X);
         exit when abs Term > abs Prev;
         case K mod 4 is
            when 1      =>
               Q := Q + Term;

            when 2      =>
               P := P - Term;

            when 3      =>
               Q := Q - Term;

            when others =>
               P := P + Term;
         end case;
         exit when abs Term < 1.0E-18;
         Prev := Term;
      end loop;
      Angle := X - (Long_Float (N) / 2.0 + 0.25) * Pi;
      return
        Fn.Sqrt (Odd / (Pi * X)) * (P * Fn.Cos (Angle) - Q * Fn.Sin (Angle));
   end Asymptotic;

   function Bessel_J (N : Natural; X : Long_Float) return Long_Float is
      Limit : constant Long_Float :=
        Long_Float'Max (30.0, 2.0 * Long_Float (N) * Long_Float (N));
   begin
      if not (X >= 0.0) or else not Is_Finite (X) then
         return 0.0;
      elsif X <= 2.0 then
         return Series (N, X);
      elsif X <= Limit then
         return Trapezoid (N, X);
      end if;
      return Asymptotic (N, X);
   end Bessel_J;

   --  The argument check of Hankel_Ogata, in the order of the Rust function.
   function Check
     (Nu : Integer; K : Long_Float; N : Natural; H : Long_Float) return Outcome
   is
   begin
      if Nu < 0 then
         return
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("nu"),
               Input_Reason => To_Text ("must be a non-negative integer")));
      elsif Nu > 1000 then
         return
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("nu"),
               Input_Reason => To_Text ("must be at most 1000")));
      elsif not (Is_Finite (K) and then K > 0.0) then
         return
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("k"),
               Input_Reason => To_Text ("must be finite and positive")));
      elsif N = 0 then
         return
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("n"),
               Input_Reason => To_Text ("must be at least 1")));
      elsif not (Is_Finite (H) and then H > 0.0) then
         return
           Failed
             ((Kind         => Invalid_Input,
               Input_Name   => To_Text ("h"),
               Input_Reason => To_Text ("must be finite and positive")));
      end if;
      return Success;
   end Check;

   procedure Hankel_Ogata
     (Nu       : Integer;
      K        : Long_Float;
      N        : Natural;
      H        : Long_Float;
      Value    : out Long_Float;
      Estimate : out Long_Float;
      Status   : out Outcome)
   is
      Overflow        : constant Outcome :=
        Failed
          ((Kind          => Ricemath_Fftlog.Overflow,
            Function_Name => To_Text ("hankel_ogata")));
      Half            : constant Natural := N / 2;
      Sum             : Long_Float := 0.0;
      Half_Sum        : Long_Float := 0.0;
      Zero            : Long_Float;
      Start           : Long_Float;
      Found           : Boolean;
      P, Slope, Y, Fx : Long_Float;
   begin
      Value := 0.0;
      Estimate := 0.0;
      Status := Check (Nu, K, N, H);
      if not Status.Ok then
         return;
      end if;
      Zero := Long_Float'Max (Long_Float (Nu), 0.5);
      for M in 1 .. N loop
         Start := (if M = 1 then Zero else Zero + 1.0);
         Next_Zero (Nu, Start, Zero, Found);
         if not Found then
            Status := Overflow;
            return;
         end if;
         Psi (H * (Zero / Pi), P, Slope);
         Y := Pi * P / H;
         Fx := F (Y / K);
         if not Is_Finite (Fx) then
            Status :=
              Failed
                ((Kind         => Invalid_Input,
                  Input_Name   => To_Text ("f"),
                  Input_Reason => To_Text ("must return finite values")));
            return;
         end if;
         Sum :=
           Sum + Pi * Weight (Nu, Zero) * Fx * Y * Bessel_J (Nu, Y) * Slope;
         if M = Half then
            Half_Sum := Sum;
         end if;
      end loop;
      declare
         Scale : constant Long_Float := 1.0 / (K * K);
         V     : constant Long_Float := Sum * Scale;
      begin
         if not Is_Finite (V) then
            Status := Overflow;
            return;
         end if;
         Value := V;
         Estimate := (if Half = 0 then abs V else abs (V - Half_Sum * Scale));
      end;
      Status := Success;
   end Hankel_Ogata;

   function Is_Finite (X : Long_Float) return Boolean
   is (X = X and then X >= -Long_Float'Last and then X <= Long_Float'Last);

   --  The first zero of J_nu above Start, found from a point after the
   --  previous zero. Found is False when there is none within 16 steps.
   procedure Next_Zero
     (Nu    : Natural;
      Start : Long_Float;
      Zero  : out Long_Float;
      Found : out Boolean)
   is
      Lo                : Long_Float := Start;
      F_Lo              : Long_Float := Bessel_J (Nu, Lo);
      Hi                : Long_Float;
      F_Hi              : Long_Float;
      A, B, Fa, Mid, Fm : Long_Float;
   begin
      Zero := 0.0;
      Found := False;
      for Step in 1 .. 16 loop
         Hi := Lo + 1.0;
         F_Hi := Bessel_J (Nu, Hi);
         if F_Lo * F_Hi <= 0.0 then
            A := Lo;
            B := Hi;
            Fa := F_Lo;
            for Bisect in 1 .. 64 loop
               Mid := (A + B) / 2.0;
               Fm := Bessel_J (Nu, Mid);
               if Fa * Fm <= 0.0 then
                  B := Mid;
               else
                  A := Mid;
                  Fa := Fm;
               end if;
            end loop;
            Zero := (A + B) / 2.0;
            Found := True;
            return;
         end if;
         Lo := Hi;
         F_Lo := F_Hi;
      end loop;
   end Next_Zero;

   --  The map psi(t) = t tanh ((pi / 2) sinh t) and its derivative.
   procedure Psi (T : Long_Float; Value, Slope : out Long_Float) is
      A : constant Long_Float := Pi * Fn.Sinh (T);
   begin
      if A > 300.0 then
         Value := T;
         Slope := 1.0;
         return;
      end if;
      Value := T * Fn.Tanh (0.5 * A);
      Slope := (Pi * T * Fn.Cosh (T) + Fn.Sinh (A)) / (1.0 + Fn.Cosh (A));
   end Psi;

   --  The power series of J_n for a small X.
   function Series (N : Natural; X : Long_Float) return Long_Float is
      Half  : constant Long_Float := X / 2.0;
      Term  : Long_Float := 1.0;
      Total : Long_Float;
   begin
      for I in 1 .. N loop
         Term := Term * Half / Long_Float (I);
      end loop;
      Total := Term;
      for K in 1 .. 40 loop
         Term := -Term * Half * Half / (Long_Float (K) * Long_Float (K + N));
         Total := Total + Term;
      end loop;
      return Total;
   end Series;

   --  The trapezoid rule on the period of the integral of Bessel.
   function Trapezoid (N : Natural; X : Long_Float) return Long_Float is
      Points : constant Natural := 2 * (Natural (X) + N) + 64;
      Step   : constant Long_Float := 2.0 * Pi / Long_Float (Points);
      Total  : Long_Float := 0.0;
      T      : Long_Float;
   begin
      for K in 0 .. Points - 1 loop
         T := Step * Long_Float (K);
         Total := Total + Fn.Cos (Long_Float (N) * T - X * Fn.Sin (T));
      end loop;
      return Total / Long_Float (Points);
   end Trapezoid;

   --  The weight w = Y_nu(j) / J_(nu+1)(j) at the zero J of J_nu.
   function Weight (Nu : Natural; J : Long_Float) return Long_Float is
      Next : constant Long_Float := Bessel_J (Nu + 1, J);
   begin
      return 2.0 / (Pi * J * Next * Next);
   end Weight;

end Ricemath_Fftlog.Ogata;
