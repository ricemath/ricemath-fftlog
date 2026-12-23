function out = amplitude_phase_std(re, im, var_re, var_im, cov)
% AMPLITUDE_PHASE_STD  C library function rm_fftlog_amplitude_phase_std and its single form.
%
% Usage:
%   out = ricemath.fftlog.amplitude_phase_std(re, im, var_re, var_im, cov)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   re  real; dimensionless
%   im  real; dimensionless
%   var_re  real; dimensionless
%   var_im  real; dimensionless
%   cov  real; dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, real, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('amplitude_phase_std', re, im, var_re, var_im, cov);
end
