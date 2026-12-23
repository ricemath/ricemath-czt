function varargout = ricemath_czt_call(name, varargin)
    % RICEMATH_CZT_CALL  Call the MEX gateway of ricemath.czt.
    %
    %   v = ricemath_czt_call('version')
    %   [r1, r2] = ricemath_czt_call(name, a1, a2, ...)
    %
    %   A single input calls the f32 export and gives single. Other real
    %   numeric input is converted to double. A slice argument is a vector.
    %
    %   Copyright (c) 2026 Kevin J. Rice (MIT License)
    if strcmp(name, 'version') || strcmp(name, 'functions')
        varargout{1} = ricemath_czt_mex(name);
        return
    end
    if strcmp(name, 'status_message')
        varargout{1} = ricemath_czt_mex(name, double(varargin{1}));
        return
    end
    use_single = false;
    args = varargin;
    for k = 1:numel(args)
        a = args{k};
        if ~isnumeric(a) && ~islogical(a)
            error('ricemath:czt:invalid_input', 'argument %d is not numeric', k);
        end
        if isa(a, 'single')
            use_single = true;
        end
        args{k} = double(a);
    end
    nout = max(nargout, 1);
    [varargout{1:nout}] = ricemath_czt_mex('call', name, use_single, args{:});
end
