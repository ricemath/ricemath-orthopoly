/* MEX gateway. Copyright (c) 2026 Kevin J. Rice. */
#include <mex.h>
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_orthopoly.h"
#include "ricemath_orthopoly_uncertain.h"
typedef int32_t (*invoke)(const double *, double *, rm_orthopoly_error *);
typedef struct {
    const char *name;
    const char *kinds;
    int fields;
    const char *labels[3];
    invoke f64;
    invoke f32;
} binding;
typedef struct {
    double scalars[6];
    const void *vectors[3];
    void *outputs[3];
    void *work;
    size_t count;
    size_t length;
    size_t work_count;
} slice_data;
typedef int32_t (*slice_invoke)(const slice_data *, rm_orthopoly_error *);
typedef struct {
    const char *name;
    const char *kinds;
    const char *labels[3];
    slice_invoke f64;
    slice_invoke f32;
    int fields;
    int length_index;
    int scalar_output;
    int work_factor;
    int triangle;
} slice_binding;
typedef int32_t (*measured_invoke)(size_t, const double *, const double *, double *, double *,
                                   double *, uint32_t *, rm_orthopoly_error *);
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    const char *labels;
    measured_invoke f64;
    measured_invoke f32;
} measured_binding;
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
    if ((size_t)(nrhs - 1) != strlen(entry->kinds) || nrhs < 2 || nrhs > 6 ||
        entry->fields < 1 || entry->fields > 3) { invalid(); return; }
    const int single = validate_shapes(nrhs, prhs) && strchr(entry->kinds, 'd') != NULL;
    const mxArray *shape = prhs[1];
    const size_t count = mxGetNumberOfElements(shape);
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const invoke call = single ? entry->f32 : entry->f64;
    mxArray *outputs[3] = {NULL, NULL, NULL};
    for (int field = 0; field < entry->fields && field < 3; ++field) {
        outputs[field] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                             precision, mxREAL);
    }
    *result = outputs[0];
    if (entry->fields > 1) {
        const char *labels[3] = {entry->labels[0], entry->labels[1], entry->labels[2]};
        *result = mxCreateStructMatrix(1, 1, entry->fields, labels);
        for (int field = 0; field < entry->fields && field < 3; ++field) {
            mxSetFieldByNumber(*result, 0, field, outputs[field]);
        }
    }
    for (size_t index = 0; index < count; ++index) {
        double inputs[5] = {0};
        double values[3] = {0};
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
        for (int field = 0; field < entry->fields && field < 3; ++field) {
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
    mxArray *outputs[3] = {NULL, NULL, NULL};
    for (int field = 0; field < entry->fields && field < 3; ++field) {
        outputs[field] = mxCreateNumericMatrix(entry->scalar_output ? 1 : (mwSize)length,
                                               1, precision, mxREAL);
        data->outputs[field] = mxGetData(outputs[field]);
    }
    *result = outputs[0];
    if (entry->fields > 1) {
        const char *labels[3] = {entry->labels[0], entry->labels[1], entry->labels[2]};
        *result = mxCreateStructMatrix(1, 1, entry->fields, labels);
        for (int field = 0; field < entry->fields && field < 3; ++field) {
            mxSetFieldByNumber(*result, 0, field, outputs[field]);
        }
    }
}
static void slice_sizes(const slice_binding *entry, slice_data *data) {
    size_t length = entry->length_index < 0 ? data->count :
                         (size_t)data->scalars[entry->length_index];
    const rm_orthopoly_error detail_empty = {0};
    if (!entry->scalar_output && length > rm_orthopoly_max_order() + 1) {
        slice_status(RM_ORTHOPOLY_ORDER_TOO_LARGE, &detail_empty);
    }
    if (entry->work_factor == 2 && (length == 0 || length > data->count)) {
        slice_status(RM_ORTHOPOLY_LENGTH_MISMATCH, &detail_empty);
    }
    if (entry->triangle) {
        if (length > rm_orthopoly_max_order() || length + 2 > SIZE_MAX / (length + 1)) {
            slice_status(RM_ORTHOPOLY_ORDER_TOO_LARGE, &detail_empty);
        }
        length = (length + 1) * (length + 2) / 2;
    }
    data->length = length;
    data->work_count = 0;
    if (entry->work_factor == 3) {
        data->work_count = rm_orthopoly_zernike_fit_work_len(length);
    } else if (entry->work_factor == 2) {
        if (data->count > SIZE_MAX / 2) { invalid(); }
        data->work_count = 2 * data->count;
    } else if (entry->work_factor == 1) {
        data->work_count = length;
    }
    if (data->work_count >= SIZE_MAX / sizeof(double) || length >= SIZE_MAX / sizeof(double)) {
        invalid();
    }
}
static void evaluate_slice(const slice_binding *entry, mxArray **result,
                           int nrhs, const mxArray **prhs) {
    if ((size_t)(nrhs - 1) != strlen(entry->kinds) || nrhs > 7) { invalid(); return; }
    slice_data data = {0};
    const int single = slice_inputs(entry, &data, nrhs, prhs);
    slice_sizes(entry, &data);
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t item_size = single ? sizeof(float) : sizeof(double);
    slice_outputs(entry, &data, result, data.length, precision);
    void *vectors[3] = {NULL, NULL, NULL};
    int vector = 0;
    for (int arg = 1; arg < nrhs; ++arg) {
        if (entry->kinds[arg - 1] != 'v') { continue; }
        vectors[vector] = copy_vector(prhs[arg], single, item_size);
        data.vectors[vector] = vectors[vector];
        ++vector;
    }
    data.work = mxCalloc(data.work_count + 1, item_size);
    rm_orthopoly_error detail = {0};
    const int32_t status = (single ? entry->f32 : entry->f64)(&data, &detail);
    mxFree(data.work);
    mxFree(vectors[0]);
    mxFree(vectors[1]);
    mxFree(vectors[2]);
    slice_status(status, &detail);
}

static void measured_check(const mxArray *array, int count) {
    if (!mxIsDouble(array) || mxIsComplex(array) || (int)mxGetNumberOfElements(array) != count) {
        invalid();
    }
}
static mxArray *measured_result(const measured_binding *entry, const double *values,
                                const double *devs, const double *grad, const uint32_t *notes) {
    const char *fields[5] = {"value", "std_dev", "gradient", "note", "names"};
    mxArray *result = mxCreateStructMatrix(1, 1, 5, fields);
    const mwSize rows = (mwSize)entry->outputs;
    const mwSize cols = (mwSize)entry->inputs;
    mxArray *value = mxCreateDoubleMatrix(rows, 1, mxREAL);
    mxArray *dev = mxCreateDoubleMatrix(rows, 1, mxREAL);
    mxArray *gradient = mxCreateDoubleMatrix(rows, cols, mxREAL);
    mxArray *note = mxCreateDoubleMatrix(rows, 2, mxREAL);
    for (mwSize row = 0; row < rows; ++row) {
        mxGetPr(value)[row] = values[row];
        mxGetPr(dev)[row] = devs[row];
        for (mwSize col = 0; col < cols; ++col) {
            mxGetPr(gradient)[(size_t)row + (size_t)col * (size_t)rows] =
                grad[(size_t)row * (size_t)cols + (size_t)col];
        }
        mxGetPr(note)[row] = (double)(notes[row] & 255u);
        mxGetPr(note)[(size_t)row + (size_t)rows] = (double)(notes[row] >> 8);
    }
    mxSetFieldByNumber(result, 0, 0, value);
    mxSetFieldByNumber(result, 0, 1, dev);
    mxSetFieldByNumber(result, 0, 2, gradient);
    mxSetFieldByNumber(result, 0, 3, note);
    mxSetFieldByNumber(result, 0, 4, mxCreateString(entry->labels));
    return result;
}
/* measured, name, n, values, std_devs, single: propagate through the C uncertainty ABI. */
static void evaluate_measured(mxArray **result, int nrhs, const mxArray **prhs) {
    char name[96];
    if (nrhs != 6 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof(name)) != 0 ||
        mxGetNumberOfElements(prhs[2]) != 1) { invalid(); return; }
    for (size_t index = 0; index < sizeof(measured_bindings) / sizeof(measured_bindings[0]);
         ++index) {
        const measured_binding *entry = &measured_bindings[index];
        if (strcmp(name, entry->name) != 0) { continue; }
        const double order = number(prhs[2], 0);
        check_integer(order, 'n');
        measured_check(prhs[3], entry->inputs);
        measured_check(prhs[4], entry->inputs);
        double out_value[2] = {0};
        double out_dev[2] = {0};
        double grad[8] = {0};
        uint32_t notes[2] = {0};
        rm_orthopoly_error detail = {0};
        const int32_t status = (mxGetScalar(prhs[5]) != 0 ? entry->f32 : entry->f64)(
            (size_t)order, mxGetPr(prhs[3]), mxGetPr(prhs[4]), out_value, out_dev, grad, notes,
            &detail);
        if (status == RM_ORTHOPOLY_BAD_STD_DEV) {
            mexErrMsgIdAndTxt("ricemath:orthopoly:bad_std_dev", "%s: %s", detail.name, detail.reason);
        }
        if (status == RM_ORTHOPOLY_UNAVAILABLE || status == RM_ORTHOPOLY_BAD_CORRELATION) {
            mexErrMsgIdAndTxt("ricemath:orthopoly:unavailable",
                              "%s: %s", detail.name, detail.reason);
        }
        slice_status(status, &detail);
        *result = measured_result(entry, out_value, out_dev, grad, notes);
        return;
    }
    invalid();
}

/* measured_recurrence, family, k, values, std_devs, single: recurrence through the C uncertainty ABI. */
static void evaluate_recurrence(mxArray **result, int nrhs, const mxArray **prhs) {
    static const measured_binding entry = {"recurrence_coefficients", 2, 2, "a,b", NULL, NULL};
    if (nrhs != 6 || mxGetNumberOfElements(prhs[1]) != 1 || mxGetNumberOfElements(prhs[2]) != 1) {
        invalid();
        return;
    }
    const double family = number(prhs[1], 0);
    const double order = number(prhs[2], 0);
    check_integer(family, 'i');
    check_integer(order, 'n');
    measured_check(prhs[3], 2);
    measured_check(prhs[4], 2);
    double out_value[2] = {0};
    double out_dev[2] = {0};
    double grad[4] = {0};
    uint32_t notes[2] = {0};
    rm_orthopoly_error detail = {0};
    int32_t status;
    if (mxGetScalar(prhs[5]) != 0) {
        const float fv[2] = {(float)mxGetPr(prhs[3])[0], (float)mxGetPr(prhs[3])[1]};
        const float fs[2] = {(float)mxGetPr(prhs[4])[0], (float)mxGetPr(prhs[4])[1]};
        float fov[2] = {0};
        float fos[2] = {0};
        float fg[4] = {0};
        status = rm_orthopoly_recurrence_coefficients_propagate_f32(
            (int32_t)family, (size_t)order, fv, fs, NULL, fov, fos, notes, fg, &detail);
        for (int i = 0; i < 2; ++i) { out_value[i] = fov[i]; out_dev[i] = fos[i]; }
        for (int i = 0; i < 4; ++i) { grad[i] = fg[i]; }
    } else {
        status = rm_orthopoly_recurrence_coefficients_propagate(
            (int32_t)family, (size_t)order, mxGetPr(prhs[3]), mxGetPr(prhs[4]), NULL, out_value,
            out_dev, notes, grad, &detail);
    }
    if (status == RM_ORTHOPOLY_BAD_STD_DEV) {
        mexErrMsgIdAndTxt("ricemath:orthopoly:bad_std_dev", "%s: %s", detail.name, detail.reason);
    }
    if (status == RM_ORTHOPOLY_UNAVAILABLE || status == RM_ORTHOPOLY_BAD_CORRELATION) {
        mexErrMsgIdAndTxt("ricemath:orthopoly:unavailable", "%s: %s", detail.name, detail.reason);
    }
    slice_status(status, &detail);
    *result = measured_result(&entry, out_value, out_dev, grad, notes);
}

static void evaluate_status_name(mxArray **result, int nrhs, const mxArray **prhs) {
    if (nrhs != 2 || mxGetNumberOfElements(prhs[1]) != 1) { invalid(); }
    const double status = number(prhs[1], 0);
    check_integer(status, 'i');
    *result = mxCreateString(rm_orthopoly_status_name((int32_t)status));
}

static void evaluate_info(const char *command, mxArray **result, int nrhs) {
    if (nrhs != 1) { invalid(); }
    if (strcmp(command, "version") == 0) {
        *result = mxCreateString(rm_orthopoly_version());
    } else if (strcmp(command, "max_order") == 0) {
        *result = mxCreateDoubleScalar((double)rm_orthopoly_max_order());
    } else if (strcmp(command, "functions") == 0) {
        const size_t count = sizeof(names) / sizeof(names[0]);
        *result = mxCreateCellMatrix((mwSize)count, 1);
        for (size_t index = 0; index < count; ++index) {
            mxSetCell(*result, (mwIndex)index, mxCreateString(names[index]));
        }
    } else { invalid(); }
}

static bool evaluate_bound(const char *command, mxArray **result, int nrhs, const mxArray **prhs) {
    for (size_t index = 0; index < sizeof(bindings) / sizeof(bindings[0]); ++index) {
        if (strcmp(command, bindings[index].name) == 0) {
            evaluate(&bindings[index], result, nrhs, prhs);
            return true;
        }
    }
    for (size_t index = 0; index < sizeof(slice_bindings) / sizeof(slice_bindings[0]); ++index) {
        if (strcmp(command, slice_bindings[index].name) == 0) {
            evaluate_slice(&slice_bindings[index], result, nrhs, prhs);
            return true;
        }
    }
    return false;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char command[96];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) { invalid(); }
    if (strcmp(command, "status_name") == 0) {
        evaluate_status_name(&plhs[0], nrhs, prhs);
        return;
    }
    if (strcmp(command, "measured_recurrence") == 0) {
        evaluate_recurrence(&plhs[0], nrhs, prhs);
        return;
    }
    if (strcmp(command, "measured") == 0) {
        evaluate_measured(&plhs[0], nrhs, prhs);
        return;
    }
    if (evaluate_bound(command, &plhs[0], nrhs, prhs)) { return; }
    evaluate_info(command, &plhs[0], nrhs);
}
