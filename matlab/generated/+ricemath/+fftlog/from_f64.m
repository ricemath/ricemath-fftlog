function out = from_f64(v)
% FROM_F64  C library function rm_fftlog_from_f64 and its single form.
%
% Usage:
%   out = ricemath.fftlog.from_f64(v)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   v  real; dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, real, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('from_f64', v);
end
