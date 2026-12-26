% EXAMPLE  Typical calls of the ricemath.fftlog functions and one error.
%
% Usage:
%   addpath('matlab/src', 'matlab/generated', 'target/matlab');
%   source('matlab/examples/example.m')
%
% The printed text is kept equal to docs/matlab.md by matlab/tests/test_docs.m.
%
% Copyright (c) 2026 Kevin J. Rice

fprintf('ln(2) = %.12g\n', ricemath.fftlog.ln(2));
fprintf('hypot(3, 4) = %.12g\n', ricemath.fftlog.hypot(3, 4));
fprintf('atan2(1, 1) = %.12g\n', ricemath.fftlog.atan2(1, 1));
grid_points = ricemath.fftlog.log_grid(1, 0.5, 3);
fprintf('log_grid = %.12g %.12g %.12g\n', grid_points);
fprintf('fht_scratch_len(8) = %.12g\n', ricemath.fftlog.fht_scratch_len(8));
[value, err] = ricemath.fftlog.reciprocal_center(0, 0);
fprintf('empty result: %d\n', isempty(value));
fprintf('status %d, kind %s\n', err.status, err.kind_name);
fprintf('message: %s\n', err.message);
