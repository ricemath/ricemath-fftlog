function out = is_finite(v)
% IS_FINITE  C library function rm_fftlog_is_finite and its single form.
%
% Usage:
%   out = ricemath.fftlog.is_finite(v)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   v  real; dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, integer, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('is_finite', v);
end
