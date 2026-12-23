/* The UDF list: one line per function. No include guard: xll.c and the harness
 * include this file several times with their own XLL_UDF.
 * XLL_UDF(shape, C function, id, Excel name, type text, argument names, help) */
XLL_UDF(CPLX, rm_fftlog_ln_gamma, ln_gamma, "FFTLOG.LN_GAMMA", "QBB$", "re,im",
        "Natural logarithm of the complex gamma function. One row: re, im (dimensionless).")
XLL_UDF(COEFF, rm_fftlog_coefficients, coefficients, "FFTLOG.COEFFICIENTS", "QBBBBB$",
        "mu,bias,n,dln,offset",
        "FFTLog coefficients, n / 2 + 1 complex items as one column of re, im values (dimensionless).")
XLL_UDF(SCALAR4, rm_fftlog_low_ringing_offset, low_ringing_offset, "FFTLOG.LOW_RINGING_OFFSET",
        "QBBBB$", "mu,bias,dln,initial",
        "Low-ringing offset in natural-log units. Inputs are dimensionless.")
XLL_UDF(GRID, rm_fftlog_log_grid, log_grid, "FFTLOG.LOG_GRID", "QBBB$", "center,dln,n",
        "Points of the logarithmic grid as one column, in the unit of center. dln is in natural-log units.")
