function varargout = ricemath_fftlog_call(name, varargin)
    % RICEMATH_FFTLOG_CALL  Forward a call of a ricemath.fftlog wrapper to the MEX gateway.
    %
    % Usage:
    %   out = ricemath_fftlog_call(name, arg1, arg2, ...)
    %   [out, out_std] = ricemath_fftlog_call(name, arg1, arg2, ...)
    %
    % Inputs: name is the C function name without the rm_fftlog_ prefix; the other
    % inputs are the arguments of the function. The name 'version' gives the version.
    %
    % Outputs: the results of the C library (one or two).
    %
    % Copyright (c) 2026 Kevin J. Rice

    if strcmp(name, 'version')
        varargout{1} = ricemath_fftlog_mex('version');
    else
        [varargout{1:max(nargout, 1)}] = ricemath_fftlog_mex('call', name, varargin{:});
    end
end
