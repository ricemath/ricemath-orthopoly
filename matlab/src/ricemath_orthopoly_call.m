function [result, err] = ricemath_orthopoly_call(name, slice, varargin)
    % Broadcast real inputs and call the common MEX gateway.
    % One output: a C status throws. Two outputs: err holds the status and detail.
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    try
        result = call_gateway(name, slice, varargin);
    catch exception
        prefix = 'ricemath:orthopoly:';
        if ~strncmp(exception.identifier, prefix, numel(prefix))
            rethrow(exception);
        end
        err = error_struct(exception.identifier(numel(prefix) + 1:end), exception.message);
        if nargout < 2
            error(exception.identifier, '%s', err.message);
        end
        result = [];
    end
end

function result = call_gateway(name, slice, args)
    if ~slice && all(cellfun(@isscalar, args))
        for index = 1:numel(args)
            check_real(args{index});
            if ~isa(args{index}, 'single')
                args{index} = double(args{index});
            end
        end
        result = ricemath_orthopoly_mex(name, args{:});
        return
    end
    if slice
        use_single = any(cellfun(@(v) isa(v, 'single'), args));
        for index = 1:numel(args)
            value = args{index};
            check_real(value);
            if use_single
                args{index} = single(value);
            else
                args{index} = double(value);
            end
        end
        result = ricemath_orthopoly_mex(name, args{:});
        return
    end
    shape = 0;
    for index = 1:numel(args)
        check_real(args{index});
        shape = bsxfun(@plus, shape, zeros(size(args{index})));
    end
    for index = 1:numel(args)
        value = args{index};
        if ~isa(value, 'single')
            value = double(value);
        end
        dimensions = size(shape);
        sizes = size(value);
        sizes(end + 1:numel(dimensions)) = 1;
        args{index} = repmat(value, dimensions ./ max(sizes, 1));
    end
    result = ricemath_orthopoly_mex(name, args{:});
end

function check_real(value)
    if ~isnumeric(value) || ~isreal(value) || issparse(value)
        error('ricemath:orthopoly:invalid_input', 'Inputs must be full real numeric arrays');
    end
end

function err = error_struct(kind, text)
    % Build err from the gateway text "name: reason (value=V, limit=L)".
    text = regexprep(text, '^ricemath_orthopoly_mex:\s*', '');
    pattern = '^([^:]*):\s*(.*?)\s*(\(value=(\d+), limit=(\d+)\))?$';
    parts = regexp(text, pattern, 'tokens', 'once');
    err = struct('status', status_code(kind), 'kind_name', kind, 'message', text);
    if isempty(parts)
        return
    end
    parts(end + 1:5) = {''};
    name = parts{1};
    reason = parts{2};
    value = [];
    limit = [];
    if numel(parts) >= 5 && ~isempty(parts{4})
        value = str2double(parts{4});
        limit = str2double(parts{5});
    end
    switch kind
        case 'invalid_input'
            err.name = name;
            err.reason = reason;
            err.message = ['invalid input ', name, ': ', reason];
        case 'order_too_large'
            err.name = name;
            err = add_numbers(err, value, limit);
            err.message = [name, ' is above the limit'];
            if ~isempty(value)
                err.message = [name, ' = ', number_text(value), ' is above the limit ', ...
                               number_text(limit)];
            end
        case 'length_mismatch'
            err.name = name;
            err = add_numbers(err, value, limit);
            err.message = ['slice ', name, ' has the wrong length'];
            if ~isempty(value)
                err.message = ['slice ', name, ' has length ', number_text(value), ...
                               ', it must have length ', number_text(limit)];
            end
        case 'empty_slice'
            err.name = name;
            err.message = ['slice ', name, ' is empty'];
        case 'no_convergence'
            err.reason = reason;
            err.message = ['no convergence: ', reason];
    end
end

function err = add_numbers(err, value, limit)
    if ~isempty(value)
        err.value = value;
        err.limit = limit;
    end
end

function code = status_code(kind)
    names = {'ok', 'invalid_input', 'order_too_large', 'length_mismatch', 'empty_slice', ...
             'no_convergence', 'null_pointer', 'panic', 'unknown_error', 'unknown_family'};
    code = find(strcmp(names, kind), 1) - 1;
    if isempty(code)
        code = 8;
    end
end

function text = number_text(value)
    % Match Rust integer Display without switching to scientific notation.
    text = sprintf('%.17g', value);
end
