/* Build and run as described in "Numbers with an uncertainty" of docs/c-api.md. */
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <stdio.h>

/* Print one measured output. The note is read even when the status is 0. */
static void show(const char *label, const rm_measured_out *o) {
    if ((o->note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE) {
        printf("%s: unavailable (%s)\n", label, rm_orthopoly_note_text(o->note));
        return;
    }
    printf("%s: %.6g +- %.3g", label, o->value, o->std_dev);
    if (o->note != RM_ORTHOPOLY_NOTE_NONE) {
        printf(" [warning: %s]", rm_orthopoly_note_text(o->note));
    }
    printf("\n");
}

/* Call the measured generalized Laguerre value and report the status before any output. */
static void run_value(const char *label, double alpha, double alpha_sd, double x, double x_sd) {
    rm_measured_out out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_gen_laguerre_l_u(
        3, (rm_measured){alpha, alpha_sd}, (rm_measured){x, x_sd}, &out, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        printf("%s: error %d, name = %s\n", label, (int)status, detail.name);
        return;
    }
    show(label, &out);
}

/* Print a value and derivative pair of the Hermite polynomial; return 1 when only one is unavailable. */
static int run_pair(const char *label, size_t n, double x, double sd, int quiet) {
    rm_measured_pair_out out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_hermite_h_with_derivative_u(n, (rm_measured){x, sd}, &out, &detail);
    int value_gone = (out.value.note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
    int derivative_gone = (out.derivative.note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
    if (status != RM_ORTHOPOLY_OK) {
        if (!quiet) {
            printf("%s\n  error %d\n", label, (int)status);
        }
        return 0;
    }
    if (quiet && value_gone == derivative_gone) {
        return 0;
    }
    printf("%s\n", label);
    show("  value", &out.value);
    show("  derivative", &out.derivative);
    return 1;
}

int main(void) {
    double plain;
    rm_orthopoly_error detail;
    static const double points[4] = {2.0, 6.0, 20.0, 60.0};
    size_t n;
    int32_t status = rm_orthopoly_gen_laguerre_l(3, 0.5, 1.2, &plain, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        return 1;
    }
    printf("plain L_3(0.5; 1.2) = %.6g\n", plain);
    run_value("ordinary", 0.5, 0.01, 1.2, 0.05);
    run_value("near the limit", -0.95, 0.05, 1.2, 0.05);
    run_value("bad std_dev", 0.5, -1.0, 1.2, 0.05);
    run_value("outside the range", -2.0, 0.01, 1.2, 0.05);
    run_pair("pair, ordinary", 3, 0.5, 0.01, 0);
    run_pair("pair, too large", 100, 1e30, 1.0, 0);
    /* Look for an order where only one output of the pair is unavailable. */
    for (n = 4; n < 2000; ++n) {
        double x = points[n % 4];
        if (run_pair("pair, one output unavailable", n, x, 0.001, 1)) {
            break;
        }
    }
    return 0;
}
