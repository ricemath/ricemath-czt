function text = status_message(status)
% STATUS_MESSAGE  The short text that the C library gives for a status number.
%
%   text = ricemath.czt.status_message(status)
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
  text = ricemath_czt_call('status_message', status);
end
