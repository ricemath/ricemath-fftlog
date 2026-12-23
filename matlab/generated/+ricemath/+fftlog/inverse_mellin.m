function varargout = inverse_mellin(a, dln, c)
% INVERSE_MELLIN  C library function rm_fftlog_inverse_mellin with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.inverse_mellin(a, dln, c)
%   [out, err] = ricemath.fftlog.inverse_mellin(a, dln, c)
%
% Inputs:
%   a  complex vector; sample units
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

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('inverse_mellin', a, dln, c);
end
