function varargout = mellin_scratch_len(n)
% MELLIN_SCRATCH_LEN  C library function rm_fftlog_mellin_scratch_len and its single form.
%
% Usage:
%   out = ricemath.fftlog.mellin_scratch_len(n)
%   [out, err] = ricemath.fftlog.mellin_scratch_len(n)
%
% Inputs (arrays; a scalar is broadcast; the input shape is kept):
%   n  non-negative integer count; number of points
% A single input calls the single-precision export and gives single.
%
% Output: out, non-negative integer count, same shape as the inputs.
%
% Errors: a C status throws ricemath:fftlog:<kind>, with kind one of
% invalid, length, overflow, null, internal, and the detail text.
% With one more output than the results, a C status does not throw: the results
% are [] and err holds status, kind_name, message and the detail fields.
%
% Copyright (c) 2026 Kevin J. Rice

  [varargout{1:max(nargout, 1)}] = ricemath_fftlog_call('mellin_scratch_len', n);
end
