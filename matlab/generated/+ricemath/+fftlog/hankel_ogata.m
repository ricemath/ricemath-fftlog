function varargout = hankel_ogata(f, nu, k, n, h)
% HANKEL_OGATA  C library function rm_fftlog_hankel_ogata with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.hankel_ogata(f, nu, k, n, h)
%   [out, err] = ricemath.fftlog.hankel_ogata(f, nu, k, n, h)
%
% Inputs:
%   f  function handle; f(x) gives a real scalar
%   nu  integer; dimensionless
%   k  real; dimensionless
%   n  non-negative integer count; number of points
%   h  real; dimensionless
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

  ricemath_fftlog_guard('clear');
  guarded = @(x) ricemath_fftlog_guard('call', f, x);
  try
    [varargout{1:max(nargout, 1)}] = ...
        ricemath_fftlog_call('hankel_ogata', guarded, nu, k, n, h);
  catch err
    saved = ricemath_fftlog_guard('take');
    if ! isempty(saved)
      rethrow(saved);
    end
    rethrow(err);
  end
  saved = ricemath_fftlog_guard('take');
  if ! isempty(saved)
    rethrow(saved);
  end
end
