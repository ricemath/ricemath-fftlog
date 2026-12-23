function out = new(re, im)
% NEW  C library function rm_fftlog_new and its single form.
%
% Usage:
%   out = ricemath.fftlog.new(re, im)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   re  real; dimensionless
%   im  real; dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, complex, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('new', re, im);
end
