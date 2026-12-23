function varargout = mellin(a, dln, c)
% MELLIN  C library function rm_fftlog_mellin with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.mellin(a, dln, c)
%   [out, err] = ricemath.fftlog.mellin(a, dln, c)
%
% Inputs:
%   a  real vector; sample units
%   dln  real; step of the logarithmic grid, dimensionless
%   c  real; real part of the Mellin exponent, dimensionless
% A single input calls the single-precision export and gives single.
%
% Outputs: column vectors; the buffer sizes follow docs/c-api.md.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
% With one more output than the results, a C status does not throw: the results
% are [] and err holds status, kind_name, message and the detail fields.
%
% Copyright (c) 2026 Kevin J. Rice

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('mellin', a, dln, c);
end
