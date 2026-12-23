function out = hankel_ogata_nodes(nu, k, n, h)
% HANKEL_OGATA_NODES  C library function rm_fftlog_hankel_ogata_nodes with caller buffers.
%
% Usage:
%   out = ricemath.fftlog.hankel_ogata_nodes(nu, k, n, h)
%
% Inputs:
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
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_fftlog_call('hankel_ogata_nodes', nu, k, n, h);
end
