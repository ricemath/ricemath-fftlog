function varargout = ispherical_bessel_u(a, std_dev, mu, dln, offset, bias)
% ISPHERICAL_BESSEL_U  C library function rm_fftlog_ispherical_bessel_u with caller buffers.
%
% Usage:
%   [out, out_std] = ricemath.fftlog.ispherical_bessel_u(a, std_dev, mu, dln, offset, bias)
%
% Inputs:
%   a  real vector; sample units
%   std_dev  real vector; sample units
%   mu  real; order of the transform, dimensionless
%   dln  real; step of the logarithmic grid, dimensionless
%   offset  real; grid offset, dimensionless
%   bias  real; power-law bias, dimensionless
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

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('ispherical_bessel_u', a, std_dev, mu, dln, offset, bias);
end
