/* Build and run as described in docs/c-api.md. */
#include "ricemath_orthopoly.h"
#include <inttypes.h>
#include <stdio.h>

#define CHECK(call) do { if ((call) != RM_ORTHOPOLY_OK) { return 1; } } while (0)

int main(void) {
    double value;
    double nodes[5];
    double weights[5];
    double work[5];
    double alpha;
    double beta;
    double integral = 0;
    float jvalue;
    float derivative;
    rm_orthopoly_error detail;
    int32_t status;
    size_t i;

    CHECK(rm_orthopoly_legendre_p(3, 0.5, &value, &detail));
    printf("P_3(0.5) = %.15g\n", value);
    CHECK(rm_orthopoly_jacobi_p_with_derivative_f32(
        4, 0.5f, -0.25f, 0.3f, &jvalue, &derivative, &detail));
    printf("Jacobi f32: value = %.6g, derivative = %.6g\n",
           (double)jvalue, (double)derivative);
    CHECK(rm_orthopoly_gauss_legendre(nodes, weights, 3, &detail));
    for (i = 0; i < 3; ++i) {
        printf("Legendre: node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
    }
    CHECK(rm_orthopoly_gauss_hermite(nodes, weights, work, 5, &detail));
    for (i = 0; i < 5; ++i) {
        integral += weights[i] * nodes[i] * nodes[i] * nodes[i] * nodes[i];
    }
    printf("Integral x^4 exp(-x^2) = %.15g\n", integral);
    CHECK(rm_orthopoly_recurrence_coefficients(
        RM_ORTHOPOLY_FAMILY_LAGUERRE, 0.5, 0, 2, &alpha, &beta, &detail));
    printf("Laguerre: alpha_2 = %.15g, beta_2 = %.15g\n", alpha, beta);
    status = rm_orthopoly_gegenbauer_c(3, 0, 0.5, &value, &detail);
    printf("Gegenbauer: status = %" PRId32 " (%s), name = %s, reason = %s\n",
           status, rm_orthopoly_status_name(status), detail.name, detail.reason);
    return 0;
}
