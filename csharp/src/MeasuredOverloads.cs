// Measured overloads and propagate methods. Each calls one C _propagate function.
namespace RiceMath.Orthopoly;

public static unsafe partial class Orthopoly
{
    /// <summary>Value of order n of LegendreP for measured inputs (x).</summary>
    public static MeasuredResult LegendreP(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return LegendrePPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="LegendreP(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult LegendrePPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.legendre_p_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of LegendreP for measured inputs (x).</summary>
    public static MeasuredDerivative LegendrePWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return LegendrePWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="LegendrePWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative LegendrePWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.legendre_p_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of ChebyshevT for measured inputs (x).</summary>
    public static MeasuredResult ChebyshevT(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return ChebyshevTPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="ChebyshevT(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult ChebyshevTPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.chebyshev_t_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of ChebyshevT for measured inputs (x).</summary>
    public static MeasuredDerivative ChebyshevTWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return ChebyshevTWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="ChebyshevTWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative ChebyshevTWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.chebyshev_t_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of ChebyshevU for measured inputs (x).</summary>
    public static MeasuredResult ChebyshevU(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return ChebyshevUPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="ChebyshevU(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult ChebyshevUPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.chebyshev_u_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of ChebyshevU for measured inputs (x).</summary>
    public static MeasuredDerivative ChebyshevUWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return ChebyshevUWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="ChebyshevUWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative ChebyshevUWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.chebyshev_u_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of HermiteH for measured inputs (x).</summary>
    public static MeasuredResult HermiteH(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return HermiteHPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="HermiteH(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult HermiteHPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.hermite_h_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of HermiteH for measured inputs (x).</summary>
    public static MeasuredDerivative HermiteHWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return HermiteHWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="HermiteHWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative HermiteHWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.hermite_h_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of HermiteHe for measured inputs (x).</summary>
    public static MeasuredResult HermiteHe(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return HermiteHePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="HermiteHe(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult HermiteHePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.hermite_he_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of HermiteHe for measured inputs (x).</summary>
    public static MeasuredDerivative HermiteHeWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return HermiteHeWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="HermiteHeWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative HermiteHeWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.hermite_he_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of LaguerreL for measured inputs (x).</summary>
    public static MeasuredResult LaguerreL(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return LaguerreLPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="LaguerreL(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult LaguerreLPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.laguerre_l_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of LaguerreL for measured inputs (x).</summary>
    public static MeasuredDerivative LaguerreLWithDerivative(nuint n, Measured x)
    {
        var (v, s) = Pack(new[] { "x" }, x);
        return LaguerreLWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="LaguerreLWithDerivative(nuint, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative LaguerreLWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.laguerre_l_with_derivative_propagate, n, new[] { "x" }, value, stdDev, corr);

    /// <summary>Value of order n of GenLaguerreL for measured inputs (alpha, x).</summary>
    public static MeasuredResult GenLaguerreL(nuint n, Measured alpha, Measured x)
    {
        var (v, s) = Pack(new[] { "alpha", "x" }, alpha, x);
        return GenLaguerreLPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="GenLaguerreL(nuint, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult GenLaguerreLPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.gen_laguerre_l_propagate, n, new[] { "alpha", "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of GenLaguerreL for measured inputs (alpha, x).</summary>
    public static MeasuredDerivative GenLaguerreLWithDerivative(nuint n, Measured alpha, Measured x)
    {
        var (v, s) = Pack(new[] { "alpha", "x" }, alpha, x);
        return GenLaguerreLWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="GenLaguerreLWithDerivative(nuint, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative GenLaguerreLWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.gen_laguerre_l_with_derivative_propagate, n, new[] { "alpha", "x" }, value, stdDev, corr);

    /// <summary>Value of order n of GegenbauerC for measured inputs (lambda, x).</summary>
    public static MeasuredResult GegenbauerC(nuint n, Measured lambda, Measured x)
    {
        var (v, s) = Pack(new[] { "lambda", "x" }, lambda, x);
        return GegenbauerCPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="GegenbauerC(nuint, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult GegenbauerCPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.gegenbauer_c_propagate, n, new[] { "lambda", "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of GegenbauerC for measured inputs (lambda, x).</summary>
    public static MeasuredDerivative GegenbauerCWithDerivative(nuint n, Measured lambda, Measured x)
    {
        var (v, s) = Pack(new[] { "lambda", "x" }, lambda, x);
        return GegenbauerCWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="GegenbauerCWithDerivative(nuint, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative GegenbauerCWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.gegenbauer_c_with_derivative_propagate, n, new[] { "lambda", "x" }, value, stdDev, corr);

    /// <summary>Value of order n of JacobiP for measured inputs (alpha, beta, x).</summary>
    public static MeasuredResult JacobiP(nuint n, Measured alpha, Measured beta, Measured x)
    {
        var (v, s) = Pack(new[] { "alpha", "beta", "x" }, alpha, beta, x);
        return JacobiPPropagate(n, v, s);
    }

    /// <summary>Same as <see cref="JacobiP(nuint, Measured, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredResult JacobiPPropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => One(&Native.jacobi_p_propagate, n, new[] { "alpha", "beta", "x" }, value, stdDev, corr);

    /// <summary>Value and first derivative of order n of JacobiP for measured inputs (alpha, beta, x).</summary>
    public static MeasuredDerivative JacobiPWithDerivative(nuint n, Measured alpha, Measured beta, Measured x)
    {
        var (v, s) = Pack(new[] { "alpha", "beta", "x" }, alpha, beta, x);
        return JacobiPWithDerivativePropagate(n, v, s);
    }

    /// <summary>Same as <see cref="JacobiPWithDerivative(nuint, Measured, Measured, Measured)"/> with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredDerivative JacobiPWithDerivativePropagate(nuint n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
        => Two(&Native.jacobi_p_with_derivative_propagate, n, new[] { "alpha", "beta", "x" }, value, stdDev, corr);

}
