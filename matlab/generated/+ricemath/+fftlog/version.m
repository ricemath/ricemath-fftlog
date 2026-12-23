function v = version()
% VERSION  Version of the ricemath.fftlog crate.
%
% Usage:
%   v = ricemath.fftlog.version()
%
% Output: v, char row vector, the version of Cargo.toml.
%
% Copyright (c) 2026 Kevin J. Rice

  v = ricemath_fftlog_call('version');
end
