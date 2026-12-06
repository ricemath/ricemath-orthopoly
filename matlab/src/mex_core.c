/* MEX gateway. Copyright (c) 2026 Kevin J. Rice. */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_orthopoly.h"
typedef int32_t (*invoke)(const double *, double *, rm_orthopoly_error *);
typedef struct {
    const char *name;
    const char *kinds;
    int fields;
    const char *labels[2];
    invoke f64;
    invoke f32;
} binding;
typedef struct {
    double scalars[5];
    const void *vectors[2];
    void *outputs[2];
    void *work;
    size_t count;
} slice_data;
typedef int32_t (*slice_invoke)(const slice_data *, rm_orthopoly_error *);
typedef struct {
    const char *name;
    const char *kinds;
    const char *labels[2];
    slice_invoke f64;
    slice_invoke f32;
    int fields;
    int length_index;
    int scalar_output;
    int work_factor;
} slice_binding;
#include "ricemath_orthopoly_mex_table.h"
static void invalid(void) {
    mexErrMsgIdAndTxt("ricemath:orthopoly:invalid_input", "Invalid command, type, shape or argument count");
}
static double number(const mxArray *array, size_t index) {
    if ((!mxIsDouble(array) && !mxIsSingle(array)) || mxIsComplex(array) || mxIsSparse(array)) {
        invalid();
    }
    return mxIsSingle(array) ? (double)((const float *)mxGetData(array))[index]
                             : ((const double *)mxGetData(array))[index];
}
static void check_integer(double value, char kind) {
    if (kind == 'd') { return; }
    if (!isfinite(value) || floor(value) != value ||
        (kind == 'n' && (value < 0 || value >= (double)SIZE_MAX)) ||
        (kind == 'i' && (value < INT32_MIN || value > INT32_MAX))) { invalid(); }
}
static int validate_shapes(int nrhs, const mxArray **prhs) {
    const mxArray *shape = prhs[1];
    int single = 0;
    for (int arg = 1; arg < nrhs; ++arg) {
        const mxArray *input = prhs[arg];
        if ((!mxIsDouble(input) && !mxIsSingle(input)) || mxIsComplex(input) || mxIsSparse(input) ||
            mxGetNumberOfDimensions(input) != mxGetNumberOfDimensions(shape) ||
            memcmp(mxGetDimensions(input), mxGetDimensions(shape),
                   (size_t)mxGetNumberOfDimensions(shape) * sizeof(mwSize)) != 0) { invalid(); }
        single |= mxIsSingle(input);
    }
    return single;
}
static void store(const mxArray *output, size_t index, double value) {
    if (mxIsSingle(output)) { ((float *)mxGetData(output))[index] = (float)value; }
    else { ((double *)mxGetData(output))[index] = value; }
}
static void evaluate(const binding *entry, mxArray **result, int nrhs, const mxArray **prhs) {
    if ((size_t)(nrhs - 1) != strlen(entry->kinds) || nrhs < 2 || nrhs > 5 ||
        entry->fields < 1 || entry->fields > 2) { invalid(); return; }
    const int single = validate_shapes(nrhs, prhs);
    const mxArray *shape = prhs[1];
    const size_t count = mxGetNumberOfElements(shape);
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const invoke call = single ? entry->f32 : entry->f64;
    mxArray *outputs[2] = {NULL, NULL};
    for (int field = 0; field < entry->fields && field < 2; ++field) {
        outputs[field] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                             precision, mxREAL);
    }
    *result = outputs[0];
    if (entry->fields > 1) {
        const char *labels[2] = {entry->labels[0], entry->labels[1]};
        *result = mxCreateStructMatrix(1, 1, entry->fields, labels);
        for (int field = 0; field < entry->fields && field < 2; ++field) {
            mxSetFieldByNumber(*result, 0, field, outputs[field]);
        }
    }
    for (size_t index = 0; index < count; ++index) {
        double inputs[4] = {0};
        double values[2] = {0};
        for (int arg = 1; arg < nrhs; ++arg) {
            inputs[arg - 1] = number(prhs[arg], index);
            check_integer(inputs[arg - 1], entry->kinds[arg - 1]);
        }
        rm_orthopoly_error detail = {0};
        const int32_t status = call(inputs, values, &detail);
        if (status != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:orthopoly:%s",
                           rm_orthopoly_status_name(status));
            mexErrMsgIdAndTxt(identifier, "%s: %s (value=%llu, limit=%llu)", detail.name,
                               detail.reason, (unsigned long long)detail.value,
                               (unsigned long long)detail.limit);
        }
        for (int field = 0; field < entry->fields && field < 2; ++field) {
            store(outputs[field], index, values[field]);
        }
    }
}
static void slice_status(int32_t status, const rm_orthopoly_error *detail) {
    if (status != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:orthopoly:%s",
                       rm_orthopoly_status_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->name, detail->reason);
    }
}
static int slice_inputs(const slice_binding *entry, slice_data *data,
                        int nrhs, const mxArray **prhs) {
    int single = 0;
    int vectors = 0;
    for (int arg = 1; arg < nrhs; ++arg) {
        const mxArray *input = prhs[arg];
        const size_t count = mxGetNumberOfElements(input);
        const char kind = entry->kinds[arg - 1];
        if ((!mxIsDouble(input) && !mxIsSingle(input)) || mxIsComplex(input) ||
            mxIsSparse(input)) { invalid(); }
        single |= mxIsSingle(input);
        if (kind == 'v') {
            if (mxGetNumberOfDimensions(input) != 2 ||
                (count != 0 && mxGetM(input) != 1 && mxGetN(input) != 1)) { invalid(); }
            if (vectors > 0 && count != data->count) {
                const rm_orthopoly_error detail = {0};
                slice_status(RM_ORTHOPOLY_LENGTH_MISMATCH, &detail);
            }
            data->count = count;
            ++vectors;
        } else {
            if (count != 1) { invalid(); }
            data->scalars[arg - 1] = number(input, 0);
            check_integer(data->scalars[arg - 1], kind);
        }
    }
    return single;
}
static void *copy_vector(const mxArray *input, int single, size_t item_size) {
    const size_t count = mxGetNumberOfElements(input);
    void *buffer = mxCalloc(count + 1, item_size);
    for (size_t index = 0; index < count; ++index) {
        if (single) { ((float *)buffer)[index] = (float)number(input, index); }
        else { ((double *)buffer)[index] = number(input, index); }
    }
    return buffer;
}
static void slice_outputs(const slice_binding *entry, slice_data *data, mxArray **result,
                          size_t length, mxClassID precision) {
    mxArray *outputs[2] = {NULL, NULL};
    for (int field = 0; field < entry->fields && field < 2; ++field) {
        outputs[field] = mxCreateNumericMatrix(entry->scalar_output ? 1 : (mwSize)length,
                                               1, precision, mxREAL);
        data->outputs[field] = mxGetData(outputs[field]);
    }
    *result = outputs[0];
    if (entry->fields == 2) {
        const char *labels[2] = {entry->labels[0], entry->labels[1]};
        *result = mxCreateStructMatrix(1, 1, 2, labels);
        for (int field = 0; field < 2; ++field) {
            mxSetFieldByNumber(*result, 0, field, outputs[field]);
        }
    }
}
static void evaluate_slice(const slice_binding *entry, mxArray **result,
                           int nrhs, const mxArray **prhs) {
    if ((size_t)(nrhs - 1) != strlen(entry->kinds) || nrhs > 6) { invalid(); return; }
    slice_data data = {0};
    const int single = slice_inputs(entry, &data, nrhs, prhs);
    const size_t length = entry->length_index < 0 ? data.count :
                         (size_t)data.scalars[entry->length_index];
    const rm_orthopoly_error detail_empty = {0};
    if (!entry->scalar_output && length > rm_orthopoly_max_order() + 1) {
        slice_status(RM_ORTHOPOLY_ORDER_TOO_LARGE, &detail_empty);
    }
    if (entry->work_factor == 2 && (length == 0 || length > data.count)) {
        slice_status(RM_ORTHOPOLY_LENGTH_MISMATCH, &detail_empty);
    }
    const size_t work_count = entry->work_factor == 2 ? data.count : length;
    if (work_count > SIZE_MAX / (2 * sizeof(double))) { invalid(); }
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t item_size = single ? sizeof(float) : sizeof(double);
    slice_outputs(entry, &data, result, length, precision);
    void *vectors[2] = {NULL, NULL};
    int vector = 0;
    for (int arg = 1; arg < nrhs; ++arg) {
        if (entry->kinds[arg - 1] != 'v') { continue; }
        vectors[vector] = copy_vector(prhs[arg], single, item_size);
        data.vectors[vector] = vectors[vector];
        ++vector;
    }
    data.work = mxCalloc(work_count * (size_t)entry->work_factor + 1, item_size);
    rm_orthopoly_error detail = {0};
    const int32_t status = (single ? entry->f32 : entry->f64)(&data, &detail);
    mxFree(data.work);
    mxFree(vectors[0]);
    mxFree(vectors[1]);
    slice_status(status, &detail);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char command[96];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) { invalid(); }
    if (strcmp(command, "status_name") == 0) {
        if (nrhs != 2 || mxGetNumberOfElements(prhs[1]) != 1) { invalid(); }
        const double status = number(prhs[1], 0);
        check_integer(status, 'i');
        plhs[0] = mxCreateString(rm_orthopoly_status_name((int32_t)status));
        return;
    }
    for (size_t index = 0; index < sizeof(bindings) / sizeof(bindings[0]); ++index) {
        if (strcmp(command, bindings[index].name) == 0) {
            evaluate(&bindings[index], &plhs[0], nrhs, prhs);
            return;
        }
    }
    for (size_t index = 0; index < sizeof(slice_bindings) / sizeof(slice_bindings[0]); ++index) {
        if (strcmp(command, slice_bindings[index].name) == 0) {
            evaluate_slice(&slice_bindings[index], &plhs[0], nrhs, prhs);
            return;
        }
    }
    if (nrhs != 1) { invalid(); }
    if (strcmp(command, "version") == 0) { plhs[0] = mxCreateString(rm_orthopoly_version()); }
    else if (strcmp(command, "max_order") == 0) {
        plhs[0] = mxCreateDoubleScalar((double)rm_orthopoly_max_order());
    } else if (strcmp(command, "functions") == 0) {
        const size_t count = sizeof(names) / sizeof(names[0]);
        plhs[0] = mxCreateCellMatrix((mwSize)count, 1);
        for (size_t index = 0; index < count; ++index) {
            mxSetCell(plhs[0], (mwIndex)index, mxCreateString(names[index]));
        }
    } else { invalid(); }
}
