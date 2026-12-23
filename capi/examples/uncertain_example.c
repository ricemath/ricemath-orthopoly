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

/* Call the measured Legendre value and report the status before any output. */
static void run_value(const char *label, double x, double sd) {
    rm_measured_out out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_legendre_p_u(3, (rm_measured){x, sd}, &out, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        printf("%s: error %d (%s), name = %s\n", label, (int)status,
               rm_orthopoly_status_name(status), detail.name);
        return;
    }
    show(label, &out);
}

/* The same for the value and derivative pair. */
static void run_pair(const char *label, double x, double sd) {
    rm_measured_pair_out out;
    rm_orthopoly_error detail;
    int32_t status =
        rm_orthopoly_legendre_p_with_derivative_u(3, (rm_measured){x, sd}, &out, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        printf("%s: error %d (%s)\n", label, (int)status, rm_orthopoly_status_name(status));
        return;
    }
    show("  value", &out.value);
    show("  derivative", &out.derivative);
}

int main(void) {
    double plain;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_legendre_p(3, 0.3, &plain, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        return 1;
    }
    printf("plain P_3(0.3) = %.6g\n", plain);
    run_value("ordinary", 0.3, 0.01);
    run_value("near the limit", 0.99, 0.01);
    run_value("bad std_dev", 0.3, -1.0);
    run_value("outside the range", 1.5, 0.01);
    printf("pair at 0.3\n");
    run_pair("pair", 0.3, 0.01);
    printf("pair at the limit\n");
    run_pair("pair", 1.0, 0.01);
    return 0;
}
