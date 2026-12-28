<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Orthopoly;

/** One static method for each function of the C library. */
final class Orthopoly
{
    /** Call `rm_orthopoly_legendre_p`. */
    public static function legendreP(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_legendre_p', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_f32`. */
    public static function legendrePF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_legendre_p_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative`. */
    public static function legendrePWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative_f32`. */
    public static function legendrePWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_all`. */
    public static function legendrePAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_legendre_p_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_legendre_p_all_f32`. */
    public static function legendrePAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_legendre_p_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_chebyshev_t`. */
    public static function chebyshevT(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_chebyshev_t', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_f32`. */
    public static function chebyshevTF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative`. */
    public static function chebyshevTWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative_f32`. */
    public static function chebyshevTWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_all`. */
    public static function chebyshevTAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_chebyshev_t_all_f32`. */
    public static function chebyshevTAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_chebyshev_u`. */
    public static function chebyshevU(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_chebyshev_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_f32`. */
    public static function chebyshevUF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative`. */
    public static function chebyshevUWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative_f32`. */
    public static function chebyshevUWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_all`. */
    public static function chebyshevUAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_chebyshev_u_all_f32`. */
    public static function chebyshevUAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_hermite_h`. */
    public static function hermiteH(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_hermite_h', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_f32`. */
    public static function hermiteHF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_hermite_h_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative`. */
    public static function hermiteHWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative_f32`. */
    public static function hermiteHWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_all`. */
    public static function hermiteHAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_hermite_h_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_hermite_h_all_f32`. */
    public static function hermiteHAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_hermite_h_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_hermite_he`. */
    public static function hermiteHe(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_hermite_he', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_f32`. */
    public static function hermiteHeF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_hermite_he_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative`. */
    public static function hermiteHeWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative_f32`. */
    public static function hermiteHeWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_all`. */
    public static function hermiteHeAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_hermite_he_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_hermite_he_all_f32`. */
    public static function hermiteHeAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_hermite_he_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_laguerre_l`. */
    public static function laguerreL(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_laguerre_l', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_f32`. */
    public static function laguerreLF32(int $n, float $x): float
    {
        return Runtime::call('rm_orthopoly_laguerre_l_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative`. */
    public static function laguerreLWithDerivative(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative_f32`. */
    public static function laguerreLWithDerivativeF32(int $n, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative_f32', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_all`. */
    public static function laguerreLAll(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_laguerre_l_all', [$x, $len]);
    }

    /** Call `rm_orthopoly_laguerre_l_all_f32`. */
    public static function laguerreLAllF32(float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_laguerre_l_all_f32', [$x, $len]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l`. */
    public static function genLaguerreL(int $n, float $alpha, float $x): float
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_f32`. */
    public static function genLaguerreLF32(int $n, float $alpha, float $x): float
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_f32', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative`. */
    public static function genLaguerreLWithDerivative(int $n, float $alpha, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative_f32`. */
    public static function genLaguerreLWithDerivativeF32(int $n, float $alpha, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative_f32', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_all`. */
    public static function genLaguerreLAll(float $alpha, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_all', [$alpha, $x, $len]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_all_f32`. */
    public static function genLaguerreLAllF32(float $alpha, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_all_f32', [$alpha, $x, $len]);
    }

    /** Call `rm_orthopoly_gegenbauer_c`. */
    public static function gegenbauerC(int $n, float $lambda, float $x): float
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_f32`. */
    public static function gegenbauerCF32(int $n, float $lambda, float $x): float
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_f32', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative`. */
    public static function gegenbauerCWithDerivative(int $n, float $lambda, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative_f32`. */
    public static function gegenbauerCWithDerivativeF32(int $n, float $lambda, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative_f32', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_all`. */
    public static function gegenbauerCAll(float $lambda, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_all', [$lambda, $x, $len]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_all_f32`. */
    public static function gegenbauerCAllF32(float $lambda, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_all_f32', [$lambda, $x, $len]);
    }

    /** Call `rm_orthopoly_jacobi_p`. */
    public static function jacobiP(int $n, float $alpha, float $beta, float $x): float
    {
        return Runtime::call('rm_orthopoly_jacobi_p', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_f32`. */
    public static function jacobiPF32(int $n, float $alpha, float $beta, float $x): float
    {
        return Runtime::call('rm_orthopoly_jacobi_p_f32', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative`. */
    public static function jacobiPWithDerivative(int $n, float $alpha, float $beta, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative_f32`. */
    public static function jacobiPWithDerivativeF32(int $n, float $alpha, float $beta, float $x): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative_f32', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_all`. */
    public static function jacobiPAll(float $alpha, float $beta, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_jacobi_p_all', [$alpha, $beta, $x, $len]);
    }

    /** Call `rm_orthopoly_jacobi_p_all_f32`. */
    public static function jacobiPAllF32(float $alpha, float $beta, float $x, int $len): array
    {
        return Runtime::call('rm_orthopoly_jacobi_p_all_f32', [$alpha, $beta, $x, $len]);
    }

    /** Call `rm_orthopoly_family_check`. */
    public static function familyCheck(int $family, float $a, float $b): void
    {
        Runtime::call('rm_orthopoly_family_check', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_family_check_f32`. */
    public static function familyCheckF32(int $family, float $a, float $b): void
    {
        Runtime::call('rm_orthopoly_family_check_f32', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_family_support`. */
    public static function familySupport(int $family, float $a, float $b): LoHi
    {
        return Runtime::call('rm_orthopoly_family_support', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_family_support_f32`. */
    public static function familySupportF32(int $family, float $a, float $b): LoHi
    {
        return Runtime::call('rm_orthopoly_family_support_f32', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_family_is_symmetric`. */
    public static function familyIsSymmetric(int $family, float $a, float $b): int
    {
        return Runtime::call('rm_orthopoly_family_is_symmetric', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_family_is_symmetric_f32`. */
    public static function familyIsSymmetricF32(int $family, float $a, float $b): int
    {
        return Runtime::call('rm_orthopoly_family_is_symmetric_f32', [$family, $a, $b]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients`. */
    public static function recurrenceCoefficients(int $family, float $a, float $b, int $k): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients', [$family, $a, $b, $k]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients_f32`. */
    public static function recurrenceCoefficientsF32(int $family, float $a, float $b, int $k): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients_f32', [$family, $a, $b, $k]);
    }

    /** Call `rm_orthopoly_recurrence_table`. */
    public static function recurrenceTable(int $family, float $a, float $b, int $len): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_recurrence_table', [$family, $a, $b, $len]);
    }

    /** Call `rm_orthopoly_recurrence_table_f32`. */
    public static function recurrenceTableF32(int $family, float $a, float $b, int $len): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_recurrence_table_f32', [$family, $a, $b, $len]);
    }

    /** Call `rm_orthopoly_chebyshev_series`. */
    public static function chebyshevSeries(array $coeffs, float $x): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_series', [$coeffs, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_series_f32`. */
    public static function chebyshevSeriesF32(array $coeffs, float $x): array
    {
        return Runtime::call('rm_orthopoly_chebyshev_series_f32', [$coeffs, $x]);
    }

    /** Call `rm_orthopoly_legendre_series`. */
    public static function legendreSeries(array $coeffs, float $x): array
    {
        return Runtime::call('rm_orthopoly_legendre_series', [$coeffs, $x]);
    }

    /** Call `rm_orthopoly_legendre_series_f32`. */
    public static function legendreSeriesF32(array $coeffs, float $x): array
    {
        return Runtime::call('rm_orthopoly_legendre_series_f32', [$coeffs, $x]);
    }

    /** Call `rm_orthopoly_gauss_legendre`. */
    public static function gaussLegendre(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_legendre', [$n]);
    }

    /** Call `rm_orthopoly_gauss_legendre_f32`. */
    public static function gaussLegendreF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_legendre_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_chebyshev_t`. */
    public static function gaussChebyshevT(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_chebyshev_t', [$n]);
    }

    /** Call `rm_orthopoly_gauss_chebyshev_t_f32`. */
    public static function gaussChebyshevTF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_chebyshev_t_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_chebyshev_u`. */
    public static function gaussChebyshevU(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_chebyshev_u', [$n]);
    }

    /** Call `rm_orthopoly_gauss_chebyshev_u_f32`. */
    public static function gaussChebyshevUF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_chebyshev_u_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_lobatto_legendre`. */
    public static function gaussLobattoLegendre(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_lobatto_legendre', [$n]);
    }

    /** Call `rm_orthopoly_gauss_lobatto_legendre_f32`. */
    public static function gaussLobattoLegendreF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_lobatto_legendre_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_radau_legendre`. */
    public static function gaussRadauLegendre(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_radau_legendre', [$n]);
    }

    /** Call `rm_orthopoly_gauss_radau_legendre_f32`. */
    public static function gaussRadauLegendreF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_radau_legendre_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_hermite`. */
    public static function gaussHermite(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_hermite', [$n]);
    }

    /** Call `rm_orthopoly_gauss_hermite_f32`. */
    public static function gaussHermiteF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_hermite_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_hermite_e`. */
    public static function gaussHermiteE(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_hermite_e', [$n]);
    }

    /** Call `rm_orthopoly_gauss_hermite_e_f32`. */
    public static function gaussHermiteEF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_hermite_e_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_laguerre`. */
    public static function gaussLaguerre(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_laguerre', [$n]);
    }

    /** Call `rm_orthopoly_gauss_laguerre_f32`. */
    public static function gaussLaguerreF32(int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_laguerre_f32', [$n]);
    }

    /** Call `rm_orthopoly_gauss_gen_laguerre`. */
    public static function gaussGenLaguerre(float $alpha, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_gen_laguerre', [$alpha, $n]);
    }

    /** Call `rm_orthopoly_gauss_gen_laguerre_f32`. */
    public static function gaussGenLaguerreF32(float $alpha, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_gen_laguerre_f32', [$alpha, $n]);
    }

    /** Call `rm_orthopoly_gauss_gegenbauer`. */
    public static function gaussGegenbauer(float $lambda, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_gegenbauer', [$lambda, $n]);
    }

    /** Call `rm_orthopoly_gauss_gegenbauer_f32`. */
    public static function gaussGegenbauerF32(float $lambda, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_gegenbauer_f32', [$lambda, $n]);
    }

    /** Call `rm_orthopoly_gauss_jacobi`. */
    public static function gaussJacobi(float $alpha, float $beta, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_jacobi', [$alpha, $beta, $n]);
    }

    /** Call `rm_orthopoly_gauss_jacobi_f32`. */
    public static function gaussJacobiF32(float $alpha, float $beta, int $n): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_jacobi_f32', [$alpha, $beta, $n]);
    }

    /** Call `rm_orthopoly_gauss_from_recurrence`. */
    public static function gaussFromRecurrence(array $alpha, array $beta): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_from_recurrence', [$alpha, $beta]);
    }

    /** Call `rm_orthopoly_gauss_from_recurrence_f32`. */
    public static function gaussFromRecurrenceF32(array $alpha, array $beta): NodesWeights
    {
        return Runtime::call('rm_orthopoly_gauss_from_recurrence_f32', [$alpha, $beta]);
    }

    /** Call `rm_orthopoly_stieltjes`. */
    public static function stieltjes(array $nodes, array $weights, int $m): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_stieltjes', [$nodes, $weights, $m]);
    }

    /** Call `rm_orthopoly_stieltjes_f32`. */
    public static function stieltjesF32(array $nodes, array $weights, int $m): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_stieltjes_f32', [$nodes, $weights, $m]);
    }

    /** Call `rm_orthopoly_lanczos`. */
    public static function lanczos(array $nodes, array $weights, int $m): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_lanczos', [$nodes, $weights, $m]);
    }

    /** Call `rm_orthopoly_lanczos_f32`. */
    public static function lanczosF32(array $nodes, array $weights, int $m): AlphaBeta
    {
        return Runtime::call('rm_orthopoly_lanczos_f32', [$nodes, $weights, $m]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p`. */
    public static function assocLegendreP(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_f32`. */
    public static function assocLegendrePF32(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_f32', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_with_dtheta`. */
    public static function assocLegendrePWithDtheta(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_with_dtheta', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_with_dtheta_f32`. */
    public static function assocLegendrePWithDthetaF32(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_with_dtheta_f32', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_all`. */
    public static function assocLegendrePAll(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_all', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_all_f32`. */
    public static function assocLegendrePAllF32(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_all_f32', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal`. */
    public static function assocLegendrePOrthonormal(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal_f32`. */
    public static function assocLegendrePOrthonormalF32(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal_f32', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta`. */
    public static function assocLegendrePOrthonormalWithDtheta(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32`. */
    public static function assocLegendrePOrthonormalWithDthetaF32(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal_all`. */
    public static function assocLegendrePOrthonormalAll(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal_all', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_orthonormal_all_f32`. */
    public static function assocLegendrePOrthonormalAllF32(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_orthonormal_all_f32', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt`. */
    public static function assocLegendrePSchmidt(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt_f32`. */
    public static function assocLegendrePSchmidtF32(int $l, int $m, float $x, int $phase): float
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt_f32', [$l, $m, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta`. */
    public static function assocLegendrePSchmidtWithDtheta(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32`. */
    public static function assocLegendrePSchmidtWithDthetaF32(int $l, int $m, float $theta, int $phase): ValueDtheta
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32', [$l, $m, $theta, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt_all`. */
    public static function assocLegendrePSchmidtAll(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt_all', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_assoc_legendre_p_schmidt_all_f32`. */
    public static function assocLegendrePSchmidtAllF32(int $lmax, float $x, int $phase): array
    {
        return Runtime::call('rm_orthopoly_assoc_legendre_p_schmidt_all_f32', [$lmax, $x, $phase]);
    }

    /** Call `rm_orthopoly_complex_spherical_harmonic`. */
    public static function complexSphericalHarmonic(int $l, int $m, float $theta, float $phi, int $phase): ReIm
    {
        return Runtime::call('rm_orthopoly_complex_spherical_harmonic', [$l, $m, $theta, $phi, $phase]);
    }

    /** Call `rm_orthopoly_complex_spherical_harmonic_f32`. */
    public static function complexSphericalHarmonicF32(int $l, int $m, float $theta, float $phi, int $phase): ReIm
    {
        return Runtime::call('rm_orthopoly_complex_spherical_harmonic_f32', [$l, $m, $theta, $phi, $phase]);
    }

    /** Call `rm_orthopoly_real_spherical_harmonic`. */
    public static function realSphericalHarmonic(int $l, int $m, float $theta, float $phi, int $phase): float
    {
        return Runtime::call('rm_orthopoly_real_spherical_harmonic', [$l, $m, $theta, $phi, $phase]);
    }

    /** Call `rm_orthopoly_real_spherical_harmonic_f32`. */
    public static function realSphericalHarmonicF32(int $l, int $m, float $theta, float $phi, int $phase): float
    {
        return Runtime::call('rm_orthopoly_real_spherical_harmonic_f32', [$l, $m, $theta, $phi, $phase]);
    }

    /** Call `rm_orthopoly_zernike_radial`. */
    public static function zernikeRadial(int $n, int $m, float $rho): float
    {
        return Runtime::call('rm_orthopoly_zernike_radial', [$n, $m, $rho]);
    }

    /** Call `rm_orthopoly_zernike_radial_f32`. */
    public static function zernikeRadialF32(int $n, int $m, float $rho): float
    {
        return Runtime::call('rm_orthopoly_zernike_radial_f32', [$n, $m, $rho]);
    }

    /** Call `rm_orthopoly_zernike_radial_with_derivative`. */
    public static function zernikeRadialWithDerivative(int $n, int $m, float $rho): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_zernike_radial_with_derivative', [$n, $m, $rho]);
    }

    /** Call `rm_orthopoly_zernike_radial_with_derivative_f32`. */
    public static function zernikeRadialWithDerivativeF32(int $n, int $m, float $rho): ValueDerivative
    {
        return Runtime::call('rm_orthopoly_zernike_radial_with_derivative_f32', [$n, $m, $rho]);
    }

    /** Call `rm_orthopoly_zernike`. */
    public static function zernike(int $n, int $m, float $rho, float $theta, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike', [$n, $m, $rho, $theta, $norm]);
    }

    /** Call `rm_orthopoly_zernike_f32`. */
    public static function zernikeF32(int $n, int $m, float $rho, float $theta, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike_f32', [$n, $m, $rho, $theta, $norm]);
    }

    /** Call `rm_orthopoly_zernike_with_gradient`. */
    public static function zernikeWithGradient(int $n, int $m, float $x, float $y, int $norm): ValueDxDy
    {
        return Runtime::call('rm_orthopoly_zernike_with_gradient', [$n, $m, $x, $y, $norm]);
    }

    /** Call `rm_orthopoly_zernike_with_gradient_f32`. */
    public static function zernikeWithGradientF32(int $n, int $m, float $x, float $y, int $norm): ValueDxDy
    {
        return Runtime::call('rm_orthopoly_zernike_with_gradient_f32', [$n, $m, $x, $y, $norm]);
    }

    /** Call `rm_orthopoly_zernike_wavefront`. */
    public static function zernikeWavefront(array $coeffs, int $order, int $norm, float $rho, float $theta): float
    {
        return Runtime::call('rm_orthopoly_zernike_wavefront', [$coeffs, $order, $norm, $rho, $theta]);
    }

    /** Call `rm_orthopoly_zernike_wavefront_f32`. */
    public static function zernikeWavefrontF32(array $coeffs, int $order, int $norm, float $rho, float $theta): float
    {
        return Runtime::call('rm_orthopoly_zernike_wavefront_f32', [$coeffs, $order, $norm, $rho, $theta]);
    }

    /** Call `rm_orthopoly_zernike_wavefront_with_gradient`. */
    public static function zernikeWavefrontWithGradient(array $coeffs, int $order, int $norm, float $x, float $y): ValueDxDy
    {
        return Runtime::call('rm_orthopoly_zernike_wavefront_with_gradient', [$coeffs, $order, $norm, $x, $y]);
    }

    /** Call `rm_orthopoly_zernike_wavefront_with_gradient_f32`. */
    public static function zernikeWavefrontWithGradientF32(array $coeffs, int $order, int $norm, float $x, float $y): ValueDxDy
    {
        return Runtime::call('rm_orthopoly_zernike_wavefront_with_gradient_f32', [$coeffs, $order, $norm, $x, $y]);
    }

    /** Call `rm_orthopoly_zernike_fit`. */
    public static function zernikeFit(int $order, int $norm, array $xs, array $ys, array $values, int $ncoeffs): array
    {
        return Runtime::call('rm_orthopoly_zernike_fit', [$order, $norm, $xs, $ys, $values, $ncoeffs]);
    }

    /** Call `rm_orthopoly_zernike_fit_f32`. */
    public static function zernikeFitF32(int $order, int $norm, array $xs, array $ys, array $values, int $ncoeffs): array
    {
        return Runtime::call('rm_orthopoly_zernike_fit_f32', [$order, $norm, $xs, $ys, $values, $ncoeffs]);
    }

    /** Call `rm_orthopoly_zernike_rms`. */
    public static function zernikeRms(array $coeffs, int $order, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike_rms', [$coeffs, $order, $norm]);
    }

    /** Call `rm_orthopoly_zernike_rms_f32`. */
    public static function zernikeRmsF32(array $coeffs, int $order, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike_rms_f32', [$coeffs, $order, $norm]);
    }

    /** Call `rm_orthopoly_zernike_rms_total`. */
    public static function zernikeRmsTotal(array $coeffs, int $order, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike_rms_total', [$coeffs, $order, $norm]);
    }

    /** Call `rm_orthopoly_zernike_rms_total_f32`. */
    public static function zernikeRmsTotalF32(array $coeffs, int $order, int $norm): float
    {
        return Runtime::call('rm_orthopoly_zernike_rms_total_f32', [$coeffs, $order, $norm]);
    }

    /** Call `rm_orthopoly_zernike_fit_work_len`. */
    public static function zernikeFitWorkLen(int $ncoeffs): int
    {
        return Runtime::call('rm_orthopoly_zernike_fit_work_len', [$ncoeffs]);
    }

    /** Call `rm_orthopoly_zernike_osa_to_nm`. */
    public static function zernikeOsaToNm(int $j): NM
    {
        return Runtime::call('rm_orthopoly_zernike_osa_to_nm', [$j]);
    }

    /** Call `rm_orthopoly_zernike_noll_to_nm`. */
    public static function zernikeNollToNm(int $j): NM
    {
        return Runtime::call('rm_orthopoly_zernike_noll_to_nm', [$j]);
    }

    /** Call `rm_orthopoly_zernike_nm_to_osa`. */
    public static function zernikeNmToOsa(int $n, int $m): int
    {
        return Runtime::call('rm_orthopoly_zernike_nm_to_osa', [$n, $m]);
    }

    /** Call `rm_orthopoly_zernike_nm_to_noll`. */
    public static function zernikeNmToNoll(int $n, int $m): int
    {
        return Runtime::call('rm_orthopoly_zernike_nm_to_noll', [$n, $m]);
    }

    /** Call `rm_orthopoly_status_name`. */
    public static function statusName(int $status): string
    {
        return Runtime::call('rm_orthopoly_status_name', [$status]);
    }

    /** Call `rm_orthopoly_version`. */
    public static function version(): string
    {
        return Runtime::call('rm_orthopoly_version', []);
    }

    /** Call `rm_orthopoly_max_order`. */
    public static function maxOrder(): int
    {
        return Runtime::call('rm_orthopoly_max_order', []);
    }

    /** Call `rm_orthopoly_note_text`. */
    public static function noteText(int $note): string
    {
        return Runtime::call('rm_orthopoly_note_text', [$note]);
    }

    /** Call `rm_orthopoly_chebyshev_t_propagate`. */
    public static function chebyshevTPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_t_propagate_f32`. */
    public static function chebyshevTPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative_propagate`. */
    public static function chebyshevTWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative_propagate_f32`. */
    public static function chebyshevTWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_u_propagate`. */
    public static function chebyshevUPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_u_propagate_f32`. */
    public static function chebyshevUPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative_propagate`. */
    public static function chebyshevUWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative_propagate_f32`. */
    public static function chebyshevUWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_legendre_p_propagate`. */
    public static function legendrePPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_legendre_p_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_legendre_p_propagate_f32`. */
    public static function legendrePPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_legendre_p_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative_propagate`. */
    public static function legendrePWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative_propagate_f32`. */
    public static function legendrePWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_h_propagate`. */
    public static function hermiteHPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_h_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_h_propagate_f32`. */
    public static function hermiteHPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_h_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative_propagate`. */
    public static function hermiteHWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative_propagate_f32`. */
    public static function hermiteHWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_he_propagate`. */
    public static function hermiteHePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_he_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_he_propagate_f32`. */
    public static function hermiteHePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_he_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative_propagate`. */
    public static function hermiteHeWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative_propagate_f32`. */
    public static function hermiteHeWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_laguerre_l_propagate`. */
    public static function laguerreLPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_laguerre_l_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_laguerre_l_propagate_f32`. */
    public static function laguerreLPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_laguerre_l_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative_propagate`. */
    public static function laguerreLWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative_propagate_f32`. */
    public static function laguerreLWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_propagate`. */
    public static function gegenbauerCPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_propagate_f32`. */
    public static function gegenbauerCPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative_propagate`. */
    public static function gegenbauerCWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32`. */
    public static function gegenbauerCWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_propagate`. */
    public static function genLaguerreLPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_propagate_f32`. */
    public static function genLaguerreLPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative_propagate`. */
    public static function genLaguerreLWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32`. */
    public static function genLaguerreLWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_jacobi_p_propagate`. */
    public static function jacobiPPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_jacobi_p_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_jacobi_p_propagate_f32`. */
    public static function jacobiPPropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_jacobi_p_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative_propagate`. */
    public static function jacobiPWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative_propagate', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative_propagate_f32`. */
    public static function jacobiPWithDerivativePropagateF32(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative_propagate_f32', [$n, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients_propagate`. */
    public static function recurrenceCoefficientsPropagate(int $family, int $k, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients_propagate', [$family, $k, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients_propagate_f32`. */
    public static function recurrenceCoefficientsPropagateF32(int $family, int $k, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients_propagate_f32', [$family, $k, $value, $stdDev, $corr, $gradient]);
    }

    /** Call `rm_orthopoly_chebyshev_t_u`. */
    public static function chebyshevTU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_f32_u`. */
    public static function chebyshevTF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative_u`. */
    public static function chebyshevTWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_t_with_derivative_f32_u`. */
    public static function chebyshevTWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_chebyshev_t_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_u`. */
    public static function chebyshevUU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_f32_u`. */
    public static function chebyshevUF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative_u`. */
    public static function chebyshevUWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_chebyshev_u_with_derivative_f32_u`. */
    public static function chebyshevUWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_chebyshev_u_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_u`. */
    public static function legendrePU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_legendre_p_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_f32_u`. */
    public static function legendrePF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_legendre_p_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative_u`. */
    public static function legendrePWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_legendre_p_with_derivative_f32_u`. */
    public static function legendrePWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_legendre_p_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_u`. */
    public static function hermiteHU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_hermite_h_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_f32_u`. */
    public static function hermiteHF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_hermite_h_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative_u`. */
    public static function hermiteHWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_h_with_derivative_f32_u`. */
    public static function hermiteHWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_hermite_h_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_u`. */
    public static function hermiteHeU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_hermite_he_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_f32_u`. */
    public static function hermiteHeF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_hermite_he_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative_u`. */
    public static function hermiteHeWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_hermite_he_with_derivative_f32_u`. */
    public static function hermiteHeWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_hermite_he_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_u`. */
    public static function laguerreLU(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_laguerre_l_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_f32_u`. */
    public static function laguerreLF32U(int $n, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_laguerre_l_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative_u`. */
    public static function laguerreLWithDerivativeU(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_laguerre_l_with_derivative_f32_u`. */
    public static function laguerreLWithDerivativeF32U(int $n, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_laguerre_l_with_derivative_f32_u', [$n, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_u`. */
    public static function gegenbauerCU(int $n, Measured $lambda, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_u', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_f32_u`. */
    public static function gegenbauerCF32U(int $n, Measured $lambda, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_f32_u', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative_u`. */
    public static function gegenbauerCWithDerivativeU(int $n, Measured $lambda, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative_u', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gegenbauer_c_with_derivative_f32_u`. */
    public static function gegenbauerCWithDerivativeF32U(int $n, Measured $lambda, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_gegenbauer_c_with_derivative_f32_u', [$n, $lambda, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_u`. */
    public static function genLaguerreLU(int $n, Measured $alpha, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_u', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_f32_u`. */
    public static function genLaguerreLF32U(int $n, Measured $alpha, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_f32_u', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative_u`. */
    public static function genLaguerreLWithDerivativeU(int $n, Measured $alpha, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative_u', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_gen_laguerre_l_with_derivative_f32_u`. */
    public static function genLaguerreLWithDerivativeF32U(int $n, Measured $alpha, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_gen_laguerre_l_with_derivative_f32_u', [$n, $alpha, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_u`. */
    public static function jacobiPU(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_jacobi_p_u', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_f32_u`. */
    public static function jacobiPF32U(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredResult
    {
        return Runtime::call('rm_orthopoly_jacobi_p_f32_u', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative_u`. */
    public static function jacobiPWithDerivativeU(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative_u', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_jacobi_p_with_derivative_f32_u`. */
    public static function jacobiPWithDerivativeF32U(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_jacobi_p_with_derivative_f32_u', [$n, $alpha, $beta, $x]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients_u`. */
    public static function recurrenceCoefficientsU(int $family, int $k, Measured $a, Measured $b): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients_u', [$family, $k, $a, $b]);
    }

    /** Call `rm_orthopoly_recurrence_coefficients_f32_u`. */
    public static function recurrenceCoefficientsF32U(int $family, int $k, Measured $a, Measured $b): MeasuredPair
    {
        return Runtime::call('rm_orthopoly_recurrence_coefficients_f32_u', [$family, $k, $a, $b]);
    }
}
