function result = ricemath_orthopoly_call(name, varargin)
    % Broadcast real inputs and call the common MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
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
        varargin{index} = bsxfun(@plus, value, cast(shape, class(value)));
    end
    result = ricemath_orthopoly_mex(name, varargin{:});
end
