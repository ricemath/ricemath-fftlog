function varargout = ricemath_fftlog_call(name, varargin)
    % RICEMATH_FFTLOG_CALL  Forward a call of a ricemath.fftlog wrapper to the MEX gateway.
    %
    % Usage:
    %   out = ricemath_fftlog_call(name, arg1, arg2, ...)
    %   [out, out_std] = ricemath_fftlog_call(name, arg1, arg2, ...)
    %   [out, err] = ricemath_fftlog_call(name, arg1, arg2, ...)
    %
    % Inputs: name is the C function name without the rm_fftlog_ prefix; the other
    % inputs are the arguments of the function. The name 'version' gives the version.
    %
    % Outputs: the results of the C library (one or two). With one output more than the
    % function has results, a C status does not throw: the results are [] and err is a
    % struct with status, kind_name, message, and argument and reason (the detail fields).
    % On success err is []. Without that extra output, a C status throws
    % ricemath:fftlog:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice

    if strcmp(name, 'version')
        varargout{1} = ricemath_fftlog_mex('version');
        return
    end
    two = {'fht_u', 'ifht_u', 'ispherical_bessel_u', 'mellin_u', 'spherical_bessel_u'};
    native = 1 + any(strcmp(name, two));
    wanted = max(nargout, 1);
    if wanted <= native
        [varargout{1:wanted}] = ricemath_fftlog_mex('call', name, varargin{:});
        return
    end
    try
        [varargout{1:native}] = ricemath_fftlog_mex('call', name, varargin{:});
        varargout{native + 1} = [];
    catch caught
        err = status_struct(caught);
        if isempty(err)
            rethrow(caught);
        end
        varargout = [repmat({[]}, 1, native), {err}];
    end
end

function err = status_struct(caught)
    % STATUS_STRUCT  The err struct of a ricemath:fftlog:<kind> error, or [] for any other.
    prefix = 'ricemath:fftlog:';
    err = [];
    if strncmp(caught.identifier, prefix, numel(prefix))
        kind = caught.identifier(numel(prefix) + 1:end);
        names = {'ok', 'invalid', 'length', 'overflow', 'null', 'internal'};
        status = find(strcmp(kind, names)) - 1;
        if isempty(status)
            status = 5;
        end
        err = struct('status', status, 'kind_name', kind, 'message', caught.message);
        cut = strfind(caught.message, ': ');
        if ! isempty(cut)
            err.argument = caught.message(1:cut(1) - 1);
            err.reason = caught.message(cut(1) + 2:end);
        end
    end
end
