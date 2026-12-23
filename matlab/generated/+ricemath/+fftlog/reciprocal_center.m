function out = reciprocal_center(center, offset)
% RECIPROCAL_CENTER  C library function rm_fftlog_reciprocal_center and its single form.
%
% Usage:
%   out = ricemath.fftlog.reciprocal_center(center, offset)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   center  real; grid centre, same unit as the grid
%   offset  real; grid offset, dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, real, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('reciprocal_center', center, offset);
end
