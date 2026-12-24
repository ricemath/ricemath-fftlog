function varargout = coefficients(mu, bias, n, dln, offset)
% COEFFICIENTS  C library function rm_fftlog_coefficients with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.coefficients(mu, bias, n, dln, offset)
%   [out, err] = ricemath.fftlog.coefficients(mu, bias, n, dln, offset)
%
% Inputs:
%   mu  real; order of the transform, dimensionless
%   bias  real; power-law bias, dimensionless
%   n  non-negative integer count; number of points
%   dln  real; step of the logarithmic grid, dimensionless
%   offset  real; grid offset, dimensionless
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

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('coefficients', mu, bias, n, dln, offset);
end
