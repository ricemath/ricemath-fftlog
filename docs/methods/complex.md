# Methods: complex

## Complex::new

**Calculates:** the number `re + i im` as a pair of floats, real part first.

**Equation:** `z = re + i im`. `re` and `im` have the unit of `z`.

**Steps:** the function copies its two arguments into the two fields. It does no arithmetic, no branch and no check.

**Range and errors:** every value of the float type is allowed, also `NaN` and infinity. It returns no error.

**Source:** a definition. The layout is that of a C struct with the real part first, so the C library can pass the value.

## Complex accessors

**Calculates:** nothing. The public fields `re` and `im` and the constant `ZERO` are plain data.

**Equation:** `ZERO = 0 + 0 i`.

**Steps:** a field read is a field read. `ZERO` sets both fields to the zero of the float type.

**Range and errors:** none.

**Source:** a definition.
