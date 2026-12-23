function out = ricemath_fftlog_guard(action, f, x)
    % RICEMATH_FFTLOG_GUARD  Guard a user function called from the MEX gateway.
    %
    % Usage:
    %   ricemath_fftlog_guard('clear')
    %   y = ricemath_fftlog_guard('call', f, x)
    %   saved = ricemath_fftlog_guard('take')
    %
    % The 'call' action runs f(x) and catches every error, so that no error passes
    % through the library. It keeps the first MException and gives NaN. A result
    % that is not a real scalar is an error with the identifier ricemath:fftlog:callback.
    % The 'take' action gives the kept MException (or []) and clears it.
    %
    % Copyright (c) 2026 Kevin J. Rice

    persistent saved = [];
    out = [];
    if strcmp(action, 'clear')
        saved = [];
    elseif strcmp(action, 'take')
        out = saved;
        saved = [];
    else
        out = NaN;
        try
            y = f(x);
            if ! (isnumeric(y) && isreal(y) && isscalar(y))
                error('ricemath:fftlog:callback', 'the user function must give a real scalar');
            end
            out = double(y);
        catch err
            if isempty(saved)
                saved = err;
            end
        end
    end
end
