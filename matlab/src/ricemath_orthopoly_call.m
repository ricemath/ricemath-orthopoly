function result = ricemath_orthopoly_call(name, slice, varargin)
    % Broadcast real inputs and call the common MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if slice
        use_single = any(cellfun(@(v) isa(v, 'single'), varargin));
        for index = 1:numel(varargin)
            value = varargin{index};
            if ~isnumeric(value) || ~isreal(value) || issparse(value)
                error('ricemath:orthopoly:invalid_input', ...
                      'Inputs must be full real numeric arrays');
            end
            if use_single
                varargin{index} = single(value);
            else
                varargin{index} = double(value);
            end
        end
        result = ricemath_orthopoly_mex(name, varargin{:});
        return
    end
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:orthopoly:invalid_input', 'Inputs must be full real numeric arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isa(value, 'single')
            value = double(value);
        end
        dimensions = size(shape);
        sizes = size(value);
        sizes(end + 1:numel(dimensions)) = 1;
        varargin{index} = repmat(value, dimensions ./ max(sizes, 1));
    end
    result = ricemath_orthopoly_mex(name, varargin{:});
end
