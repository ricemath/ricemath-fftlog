--  The logarithmic grid and its partner grid. This unit ports src/grid.rs.

with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;

generic
   type Real is digits <>;
   with package Cx is new Ricemath_Fftlog.Complex_Types (Real);
   with package Ops is new Ricemath_Fftlog.Float_Ops (Real);
package Ricemath_Fftlog.Grid with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit does float arithmetic.

   --  Write a logarithmic grid of Points'Length points around Center.
   --
   --  Formula: point j is center * exp ((j - (n - 1) / 2) * dln), with
   --  n = Points'Length. The neighbours have the ratio exp (dln). Each point
   --  is computed in Long_Float and rounded once to Real.
   --  Units: Center has the unit of the grid. Dln has no unit (a logarithm).
   --  Errors: Invalid_Input named "center" or "dln" when the value is not
   --  finite and positive; Length named "out" when Points is empty; Overflow
   --  named "log_grid" when a point is not finite and positive in Real.
   --  An error leaves Points unchanged.
   procedure Log_Grid
     (Center : Real;
      Dln    : Real;
      Points : in out Cx.Real_Array;
      Status : out Outcome);

   --  Give the center of the partner grid.
   --
   --  Formula: exp (offset) / center, computed in Long_Float as
   --  exp (offset - ln (center)) and rounded once to Real.
   --  Units: the product of the two centers is exp (offset).
   --  Errors: Invalid_Input named "center" when it is not finite and
   --  positive, "offset" when it is not finite; Overflow named
   --  "reciprocal_center" when the result is not finite and positive.
   procedure Reciprocal_Center
     (Center : Real;
      Offset : Real;
      Value  : in out Real;
      Status : out Outcome);

end Ricemath_Fftlog.Grid;
