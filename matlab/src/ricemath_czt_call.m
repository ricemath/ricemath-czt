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
    want_err = nargout >= 2 && nargout > output_count(name);
    if want_err
        nout = nargout - 1;
    end
    varargout = cell(1, max(nargout, 1));
    try
        [varargout{1:nout}] = ricemath_czt_mex('call', name, use_single, args{:});
    catch caught
        if ~want_err || isempty(regexp(caught.identifier, '^ricemath:czt:', 'once'))
            rethrow(caught);
        end
        varargout(1:nout) = {[]};
        varargout{nargout} = error_struct(caught);
        return
    end
    if want_err
        varargout{nargout} = [];
    end
end

function n = output_count(name)
    % Number of C outputs of a function, from the usage line of its generated wrapper.
    n = 1;
    file = fullfile(fileparts(which('ricemath_czt_call')), '..', 'generated', ...
                    '+ricemath', '+czt', [name '.m']);
    text = fileread(file);
    pattern = '^%\s+(\[?[^=\n%]*\]?)\s*=\s*ricemath\.czt\.';
    tok = regexp(text, pattern, 'tokens', 'once', 'lineanchors');
    if ~isempty(tok)
        n = numel(strfind(tok{1}, ',')) + 1;
    end
end

function err = error_struct(caught)
    % The err struct of the two-output form: status, kind_name, message, set detail fields.
    kinds = {'ok', 'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
    kind_name = regexprep(caught.identifier, '^ricemath:czt:', '');
    status = find(strcmp(kinds, kind_name)) - 1;
    if isempty(status)
        status = 5;
        kind_name = 'internal';
    end
    message = regexprep(caught.message, '^ricemath_czt_mex: ', '');
    err = struct('status', status, 'kind_name', kind_name, 'message', message);
    tok = regexp(message, '^([^:]*): (.*)$', 'tokens', 'once');
    if ~isempty(tok)
        err.name = tok{1};
        err.reason = tok{2};
    end
end
