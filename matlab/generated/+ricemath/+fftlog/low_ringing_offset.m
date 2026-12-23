function varargout = low_ringing_offset(mu, bias, dln, initial)
% LOW_RINGING_OFFSET  C library function rm_fftlog_low_ringing_offset and its single form.
%
% Usage:
%   out = ricemath.fftlog.low_ringing_offset(mu, bias, dln, initial)
%   [out, err] = ricemath.fftlog.low_ringing_offset(mu, bias, dln, initial)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   mu  real; order of the transform, dimensionless
%   bias  real; power-law bias, dimensionless
%   dln  real; step of the logarithmic grid, dimensionless
%   initial  real; start value of the offset, dimensionless
% A single input calls the single-precision export and gives single.
%
% Output: out, real, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
% With one more output than the results, a C status does not throw: the results
% are [] and err holds status, kind_name, message and the detail fields.
%
% Copyright (c) 2026 Kevin J. Rice

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('low_ringing_offset', mu, bias, dln, initial);
end
