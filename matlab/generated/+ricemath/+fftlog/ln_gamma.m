function out = ln_gamma(z)
% LN_GAMMA  C library function rm_fftlog_ln_gamma and its single form.
%
% Usage:
%   out = ricemath.fftlog.ln_gamma(z)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   z  complex; dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, complex, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('ln_gamma', z);
end
