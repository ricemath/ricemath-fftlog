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
XLL_UDF(SCALAR2, rm_fftlog_reciprocal_center, reciprocal_center, "FFTLOG.RECIPROCAL_CENTER",
        "QBB$", "center,offset",
        "Center of the reciprocal grid, in the reciprocal unit of center. offset is in natural-log units.")
XLL_UDF(SIZE1, rm_fftlog_fht_scratch_len, fht_scratch_len, "FFTLOG.FHT_SCRATCH_LEN", "QB$", "n",
        "Number of complex scratch items that FHT needs for n samples (count).")
XLL_UDF(REALT, rm_fftlog_fht, fht, "FFTLOG.FHT", "QQBBBBBB$", "a,mu,dln,offset,bias,out,scratch",
        "Fast Hankel transform. a is a column of samples; out and scratch are item counts. dln and offset are in natural-log units.")
XLL_UDF(REALT, rm_fftlog_ifht, ifht, "FFTLOG.IFHT", "QQBBBBBB$", "a,mu,dln,offset,bias,out,scratch",
        "Inverse fast Hankel transform. a is a column of samples; out and scratch are item counts. dln and offset are in natural-log units.")
XLL_UDF(SIZE1, rm_fftlog_mellin_scratch_len, mellin_scratch_len, "FFTLOG.MELLIN_SCRATCH_LEN",
        "QB$", "n", "Number of complex scratch items that MELLIN needs for n samples (count).")
XLL_UDF(MELLIN, rm_fftlog_mellin, mellin, "FFTLOG.MELLIN", "QQBBBB$", "a,dln,c,out,scratch",
        "Mellin transform. Result: one column of re, im values for each output item. dln is in natural-log units.")
XLL_UDF(IMELLIN, rm_fftlog_inverse_mellin, inverse_mellin, "FFTLOG.INVERSE_MELLIN", "QQBBBB$",
        "m,dln,c,out,scratch",
        "Inverse Mellin transform. m is a column of re, im values. dln is in natural-log units.")
XLL_UDF(REALT, rm_fftlog_spherical_bessel, spherical_bessel, "FFTLOG.SPHERICAL_BESSEL", "QQBBBBBB$",
        "a,l,dln,offset,bias,out,scratch",
        "Spherical Bessel transform of order l. out and scratch are item counts. dln and offset are in natural-log units.")
XLL_UDF(REALT, rm_fftlog_ispherical_bessel, ispherical_bessel, "FFTLOG.ISPHERICAL_BESSEL",
        "QQBBBBBB$", "a,l,dln,offset,bias,out,scratch",
        "Inverse spherical Bessel transform of order l. out and scratch are item counts. dln and offset are in natural-log units.")
XLL_UDF(SIZE1, rm_fftlog_fht_u_scratch_len, fht_u_scratch_len, "FFTLOG.FHT_U_SCRATCH_LEN", "QB$",
        "n", "Number of complex scratch items that the uncertainty transforms need for n samples (count).")
XLL_UDF(UNCERT, rm_fftlog_fht_u, fht_u, "FFTLOG.FHT_U", "QQQQBBB$",
        "a,std_dev,parameters,out,out_std,scratch",
        "FHT with uncertainty. parameters: mu, dln, offset, bias. Result: out items, then out_std items, in one column.")
XLL_UDF(UNCERT, rm_fftlog_ifht_u, ifht_u, "FFTLOG.IFHT_U", "QQQQBBB$",
        "a,std_dev,parameters,out,out_std,scratch",
        "Inverse FHT with uncertainty. parameters: mu, dln, offset, bias. Result: out items, then out_std items, in one column.")
XLL_UDF(UNCERT, rm_fftlog_spherical_bessel_u, spherical_bessel_u, "FFTLOG.SPHERICAL_BESSEL_U",
        "QQQQBBB$", "a,std_dev,parameters,out,out_std,scratch",
        "Spherical Bessel transform with uncertainty. parameters: l, dln, offset, bias. Result: out items, then out_std items.")
XLL_UDF(UNCERT, rm_fftlog_ispherical_bessel_u, ispherical_bessel_u, "FFTLOG.ISPHERICAL_BESSEL_U",
        "QQQQBBB$", "a,std_dev,parameters,out,out_std,scratch",
        "Inverse spherical Bessel transform with uncertainty. parameters: l, dln, offset, bias. Result: out items, then out_std items.")
XLL_UDF(MELLINU, rm_fftlog_mellin_u, mellin_u, "FFTLOG.MELLIN_U", "QQQBBBBB$",
        "a,std_dev,dln,c,out,out_var,scratch",
        "Mellin transform with uncertainty. Result: re, im of each out item, then the out_var values (three per item), in one column.")
XLL_UDF(PAIR5, rm_fftlog_amplitude_phase_std, amplitude_phase_std, "FFTLOG.AMPLITUDE_PHASE_STD",
        "QBBBBB$", "re,im,var_re,var_im,cov",
        "Standard deviations of the amplitude and the phase of a complex value. One row: amplitude (units of re), phase (radian).")
