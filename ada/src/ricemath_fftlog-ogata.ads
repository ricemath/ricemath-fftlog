--  The Hankel integral at one point by the rule of Ogata (2005). This unit
--  ports src/ogata.rs. It works in Long_Float, as the Rust function does.

package Ricemath_Fftlog.Ogata
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  The Bessel function J_n (X) of integer order N, for X >= 0.
   --
   --  Formula: the power series for X <= 2, the trapezoid rule on
   --  (1 / 2 pi) integral cos (n t - x sin t) dt for X up to
   --  max (30, 2 n^2), and the Hankel asymptotic series above. The Rust
   --  crate calls the libm function jn here; this unit does not port it.
   --  Units: none.
   --  Errors: none; the value is 0 for X < 0 or for a value that is not a
   --  number.
   function Bessel_J (N : Natural; X : Long_Float) return Long_Float;

   --  Compute the Hankel integral for one value of K.
   --
   --  Formula: integral_0^inf f(x) J_nu(k x) x dx = k^-2 integral g(y)
   --  J_nu(y) dy for g(y) = y f(y / k). The rule is
   --  pi sum_(m=1)^n w_m g(pi psi(h xi_m) / h) J_nu(pi psi(h xi_m) / h)
   --  psi'(h xi_m), with psi(t) = t tanh ((pi / 2) sinh t), xi_m = j_(nu,m)
   --  / pi for the zeros j_(nu,m) of J_nu, and
   --  w_m = Y_nu(j) / J_(nu+1)(j) = 2 / (pi j J_(nu+1)(j)^2) (the Wronskian
   --  of J and Y at a zero of J_nu; Ada has no Y_nu function).
   --  The step H is small (for example 0.005); N terms are summed. The
   --  estimate Estimate is the absolute difference between the sum of N terms
   --  and the sum of the first N / 2 terms. It is not a bound.
   --  Units: the unit of K is the inverse of the unit of x; Value has the
   --  unit of f times the unit of x squared.
   --  Errors: Invalid_Input named "nu" (negative), "k" (not finite and
   --  positive), "n" (zero), "h" (not finite and positive), or "f" when F
   --  gives a value that is not finite. Overflow named "hankel_ogata" when a
   --  zero is not found or the result does not fit. Value and Estimate are 0
   --  on an error.
   generic
      with function F (X : Long_Float) return Long_Float;
   procedure Hankel_Ogata
     (Nu       : Integer;
      K        : Long_Float;
      N        : Natural;
      H        : Long_Float;
      Value    : out Long_Float;
      Estimate : out Long_Float;
      Status   : out Outcome);

end Ricemath_Fftlog.Ogata;
