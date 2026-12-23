function out = ricemath_fftlog_call(name, varargin)
    % RICEMATH_FFTLOG_CALL  Forward a call of a ricemath.fftlog wrapper to the MEX gateway.
    %
    % Usage:
    %   out = ricemath_fftlog_call(name, arg1, arg2, ...)
    %
    % Inputs: name is the C function name without the rm_fftlog_ prefix; the other
    % inputs are the arguments of the function. The name 'version' gives the version.
    %
    % Output: out, the result of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice

    if strcmp(name, 'version')
        out = ricemath_fftlog_mex('version');
    else
        out = ricemath_fftlog_mex('call', name, varargin{:});
    end
end
