# Batch calls

A batch call runs one plain function over a table of rows. Each result has the bits of the plain function for that row. It is a definition, not a new formula.

## ln_gamma_batch

**Calculates:** `ln_gamma(re[i] + i im[i])` for each row.

**Steps the code does:** check the lengths; call `ln_gamma` for each row; write the two parts, or NaN in both for a failed row.

**Range and errors:** `Error::Length` for a wrong slice length, with nothing written. The call returns the first failed row and the error of `ln_gamma`.

## reciprocal_center_batch

**Calculates:** `reciprocal_center(center[i], offset[i])` for each row.

**Steps the code does:** check the lengths; call `reciprocal_center` for each row; write NaN for a failed row.

**Range and errors:** as for `ln_gamma_batch`, with the error of `reciprocal_center`.

## low_ringing_offset_batch

**Calculates:** `low_ringing_offset(mu[i], bias[i], dln[i], initial[i])` for each row.

**Steps the code does:** check the lengths; call `low_ringing_offset` for each row; write NaN for a failed row.

**Range and errors:** as for `ln_gamma_batch`, with the error of `low_ringing_offset`.
