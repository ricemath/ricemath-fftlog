function out = log_grid(center, dln, n)
% LOG_GRID  C library function rm_fftlog_log_grid with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.log_grid(center, dln, n)
%
% Inputs:
%   center  real; grid centre, same unit as the grid
%   dln  real; step of the logarithmic grid, dimensionless
%   n  non-negative integer count; number of points
% A single input calls the single-precision export and gives single.
%
% Outputs: column vectors; the buffer sizes follow docs/c-api.md.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('log_grid', center, dln, n);
end
