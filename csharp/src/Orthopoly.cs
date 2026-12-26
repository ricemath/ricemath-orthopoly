// Public methods. Each method calls one C function and turns a status code into an OrthopolyException.
namespace RiceMath.Orthopoly;

/// <summary>Orthogonal polynomials, series, Gauss rules and recurrence coefficients over the C library.</summary>
public static unsafe partial class Orthopoly
{
    static Orthopoly() => Loader.Install();

    /// <summary>Value of order n of LegendreP.</summary>
    public static double LegendreP(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.legendre_p(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of LegendreP.</summary>
    public static Derivative LegendrePWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.legendre_p_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of LegendreP.</summary>
    public static double[] LegendrePAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.legendre_p_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of ChebyshevT.</summary>
    public static double ChebyshevT(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.chebyshev_t(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of ChebyshevT.</summary>
    public static Derivative ChebyshevTWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.chebyshev_t_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of ChebyshevT.</summary>
    public static double[] ChebyshevTAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.chebyshev_t_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of ChebyshevU.</summary>
    public static double ChebyshevU(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.chebyshev_u(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of ChebyshevU.</summary>
    public static Derivative ChebyshevUWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.chebyshev_u_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of ChebyshevU.</summary>
    public static double[] ChebyshevUAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.chebyshev_u_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of HermiteH.</summary>
    public static double HermiteH(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.hermite_h(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of HermiteH.</summary>
    public static Derivative HermiteHWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.hermite_h_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of HermiteH.</summary>
    public static double[] HermiteHAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.hermite_h_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of HermiteHe.</summary>
    public static double HermiteHe(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.hermite_he(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of HermiteHe.</summary>
    public static Derivative HermiteHeWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.hermite_he_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of HermiteHe.</summary>
    public static double[] HermiteHeAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.hermite_he_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of LaguerreL.</summary>
    public static double LaguerreL(nuint n, double x)
    {
        NativeError e; double v;
        int status = Native.laguerre_l(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of LaguerreL.</summary>
    public static Derivative LaguerreLWithDerivative(nuint n, double x)
    {
        NativeError e; double v; double d;
        int status = Native.laguerre_l_with_derivative(n, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of LaguerreL.</summary>
    public static double[] LaguerreLAll(double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.laguerre_l_all(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of GenLaguerreL.</summary>
    public static double GenLaguerreL(nuint n, double alpha, double x)
    {
        NativeError e; double v;
        int status = Native.gen_laguerre_l(n, alpha, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of GenLaguerreL.</summary>
    public static Derivative GenLaguerreLWithDerivative(nuint n, double alpha, double x)
    {
        NativeError e; double v; double d;
        int status = Native.gen_laguerre_l_with_derivative(n, alpha, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of GenLaguerreL.</summary>
    public static double[] GenLaguerreLAll(double alpha, double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.gen_laguerre_l_all(alpha, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of GegenbauerC.</summary>
    public static double GegenbauerC(nuint n, double lambda, double x)
    {
        NativeError e; double v;
        int status = Native.gegenbauer_c(n, lambda, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of GegenbauerC.</summary>
    public static Derivative GegenbauerCWithDerivative(nuint n, double lambda, double x)
    {
        NativeError e; double v; double d;
        int status = Native.gegenbauer_c_with_derivative(n, lambda, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of GegenbauerC.</summary>
    public static double[] GegenbauerCAll(double lambda, double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.gegenbauer_c_all(lambda, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of JacobiP.</summary>
    public static double JacobiP(nuint n, double alpha, double beta, double x)
    {
        NativeError e; double v;
        int status = Native.jacobi_p(n, alpha, beta, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of JacobiP.</summary>
    public static Derivative JacobiPWithDerivative(nuint n, double alpha, double beta, double x)
    {
        NativeError e; double v; double d;
        int status = Native.jacobi_p_with_derivative(n, alpha, beta, x, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of JacobiP.</summary>
    public static double[] JacobiPAll(double alpha, double beta, double x, int len)
    {
        var r = new double[len]; NativeError e; int status;
        fixed (double* p = r) { status = Native.jacobi_p_all(alpha, beta, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Sum of the Chebyshev series with the given coefficients at x.</summary>
    public static double ChebyshevSeries(ReadOnlySpan<double> coeffs, double x)
    {
        NativeError e; double v; int status;
        fixed (double* p = coeffs) { status = Native.chebyshev_series(p, (nuint)coeffs.Length, x, &v, &e); }
        Check(status, &e);
        return v;
    }
    
    /// <summary>Sum of the Legendre series with the given coefficients at x.</summary>
    public static double LegendreSeries(ReadOnlySpan<double> coeffs, double x)
    {
        NativeError e; double v; int status;
        fixed (double* p = coeffs) { status = Native.legendre_series(p, (nuint)coeffs.Length, x, &v, &e); }
        Check(status, &e);
        return v;
    }
    
    /// <summary>Checks the parameters of a family.</summary>
    public static void FamilyCheck(Family family, double a, double b)
    {
        NativeError e;
        int status = Native.family_check((int)family, a, b, &e);
        Check(status, &e);
    }
    
    /// <summary>Support endpoints of a family.</summary>
    public static Support FamilySupport(Family family, double a, double b)
    {
        double lo; double hi;
        int status = Native.family_support((int)family, a, b, &lo, &hi);
        CheckPlain(status);
        return new Support(lo, hi);
    }
    
    /// <summary>True when the family is symmetric.</summary>
    public static bool FamilyIsSymmetric(Family family, double a, double b)
    {
        int v;
        int status = Native.family_is_symmetric((int)family, a, b, &v);
        CheckPlain(status);
        return v != 0;
    }
    
    /// <summary>Monic recurrence pair at k.</summary>
    public static RecurrencePair RecurrenceCoefficients(Family family, double a, double b, nuint k)
    {
        NativeError e; double al; double be;
        int status = Native.recurrence_coefficients((int)family, a, b, k, &al, &be, &e);
        Check(status, &e);
        return new RecurrencePair(al, be);
    }
    
    /// <summary>Monic recurrence pairs for orders 0 to len-1.</summary>
    public static MonicPairs RecurrenceTable(Family family, double a, double b, int len)
    {
        var al = new double[len]; var be = new double[len]; NativeError e; int status;
        fixed (double* pa = al) fixed (double* pb = be) { status = Native.recurrence_table((int)family, a, b, pa, pb, (nuint)len, &e); }
        Check(status, &e);
        return new MonicPairs(al, be);
    }
    
    /// <summary>Nodes and weights of the Legendre rule with n nodes.</summary>
    public static Rule GaussLegendre(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        fixed (double* pn = nd) fixed (double* pw = w) { status = Native.gauss_legendre(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the ChebyshevT rule with n nodes.</summary>
    public static Rule GaussChebyshevT(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        fixed (double* pn = nd) fixed (double* pw = w) { status = Native.gauss_chebyshev_t(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the ChebyshevU rule with n nodes.</summary>
    public static Rule GaussChebyshevU(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        fixed (double* pn = nd) fixed (double* pw = w) { status = Native.gauss_chebyshev_u(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the LobattoLegendre rule with n nodes.</summary>
    public static Rule GaussLobattoLegendre(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        fixed (double* pn = nd) fixed (double* pw = w) { status = Native.gauss_lobatto_legendre(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the RadauLegendre rule with n nodes.</summary>
    public static Rule GaussRadauLegendre(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        fixed (double* pn = nd) fixed (double* pw = w) { status = Native.gauss_radau_legendre(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the Hermite rule with n nodes.</summary>
    public static Rule GaussHermite(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_hermite(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the HermiteE rule with n nodes.</summary>
    public static Rule GaussHermiteE(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_hermite_e(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the Laguerre rule with n nodes.</summary>
    public static Rule GaussLaguerre(int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_laguerre(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the GenLaguerre rule with n nodes.</summary>
    public static Rule GaussGenLaguerre(double alpha, int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_gen_laguerre(alpha, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the Gegenbauer rule with n nodes.</summary>
    public static Rule GaussGegenbauer(double lambda, int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_gegenbauer(lambda, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Nodes and weights of the Jacobi rule with n nodes.</summary>
    public static Rule GaussJacobi(double alpha, double beta, int n)
    {
        var nd = new double[n]; var w = new double[n]; NativeError e; int status;
        var work = new double[n];
        fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_jacobi(alpha, beta, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Gauss rule from monic recurrence coefficients.</summary>
    public static Rule GaussFromRecurrence(ReadOnlySpan<double> alpha, ReadOnlySpan<double> beta)
    {
        SameLength(alpha.Length, beta.Length, "beta");
        int n = alpha.Length;
        var nd = new double[n]; var w = new double[n]; var work = new double[n]; NativeError e; int status;
        fixed (double* pa = alpha) fixed (double* pb = beta) fixed (double* pn = nd) fixed (double* pw = w) fixed (double* pk = work) { status = Native.gauss_from_recurrence(pa, pb, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new Rule(nd, w);
    }
    
    /// <summary>Stieltjes monic pairs (m of them) from nodes and weights.</summary>
    public static MonicPairs Stieltjes(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)
    {
        SameLength(nodes.Length, weights.Length, "weights");
        var al = new double[m]; var be = new double[m]; var work = new double[2 * nodes.Length]; NativeError e; int status;
        fixed (double* pn = nodes) fixed (double* pw = weights) fixed (double* pa = al) fixed (double* pb = be) fixed (double* pk = work) { status = Native.stieltjes(pn, pw, (nuint)nodes.Length, pa, pb, (nuint)m, pk, &e); }
        Check(status, &e);
        return new MonicPairs(al, be);
    }
    
    /// <summary>Lanczos monic pairs (m of them) from nodes and weights.</summary>
    public static MonicPairs Lanczos(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)
    {
        SameLength(nodes.Length, weights.Length, "weights");
        var al = new double[m]; var be = new double[m]; var work = new double[2 * nodes.Length]; NativeError e; int status;
        fixed (double* pn = nodes) fixed (double* pw = weights) fixed (double* pa = al) fixed (double* pb = be) fixed (double* pk = work) { status = Native.lanczos(pn, pw, (nuint)nodes.Length, pa, pb, (nuint)m, pk, &e); }
        Check(status, &e);
        return new MonicPairs(al, be);
    }
    
    /// <summary>Value of order n of LegendreP.</summary>
    public static float LegendreP(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.legendre_p_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of LegendreP.</summary>
    public static DerivativeF32 LegendrePWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.legendre_p_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of LegendreP.</summary>
    public static float[] LegendrePAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.legendre_p_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of ChebyshevT.</summary>
    public static float ChebyshevT(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.chebyshev_t_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of ChebyshevT.</summary>
    public static DerivativeF32 ChebyshevTWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.chebyshev_t_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of ChebyshevT.</summary>
    public static float[] ChebyshevTAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.chebyshev_t_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of ChebyshevU.</summary>
    public static float ChebyshevU(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.chebyshev_u_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of ChebyshevU.</summary>
    public static DerivativeF32 ChebyshevUWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.chebyshev_u_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of ChebyshevU.</summary>
    public static float[] ChebyshevUAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.chebyshev_u_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of HermiteH.</summary>
    public static float HermiteH(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.hermite_h_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of HermiteH.</summary>
    public static DerivativeF32 HermiteHWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.hermite_h_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of HermiteH.</summary>
    public static float[] HermiteHAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.hermite_h_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of HermiteHe.</summary>
    public static float HermiteHe(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.hermite_he_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of HermiteHe.</summary>
    public static DerivativeF32 HermiteHeWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.hermite_he_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of HermiteHe.</summary>
    public static float[] HermiteHeAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.hermite_he_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of LaguerreL.</summary>
    public static float LaguerreL(nuint n, float x)
    {
        NativeError e; float v;
        int status = Native.laguerre_l_f32(n, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of LaguerreL.</summary>
    public static DerivativeF32 LaguerreLWithDerivative(nuint n, float x)
    {
        NativeError e; float v; float d;
        int status = Native.laguerre_l_with_derivative_f32(n, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of LaguerreL.</summary>
    public static float[] LaguerreLAll(float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.laguerre_l_all_f32(x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of GenLaguerreL.</summary>
    public static float GenLaguerreL(nuint n, float alpha, float x)
    {
        NativeError e; float v;
        int status = Native.gen_laguerre_l_f32(n, alpha, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of GenLaguerreL.</summary>
    public static DerivativeF32 GenLaguerreLWithDerivative(nuint n, float alpha, float x)
    {
        NativeError e; float v; float d;
        int status = Native.gen_laguerre_l_with_derivative_f32(n, alpha, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of GenLaguerreL.</summary>
    public static float[] GenLaguerreLAll(float alpha, float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.gen_laguerre_l_all_f32(alpha, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of GegenbauerC.</summary>
    public static float GegenbauerC(nuint n, float lambda, float x)
    {
        NativeError e; float v;
        int status = Native.gegenbauer_c_f32(n, lambda, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of GegenbauerC.</summary>
    public static DerivativeF32 GegenbauerCWithDerivative(nuint n, float lambda, float x)
    {
        NativeError e; float v; float d;
        int status = Native.gegenbauer_c_with_derivative_f32(n, lambda, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of GegenbauerC.</summary>
    public static float[] GegenbauerCAll(float lambda, float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.gegenbauer_c_all_f32(lambda, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Value of order n of JacobiP.</summary>
    public static float JacobiP(nuint n, float alpha, float beta, float x)
    {
        NativeError e; float v;
        int status = Native.jacobi_p_f32(n, alpha, beta, x, &v, &e);
        Check(status, &e);
        return v;
    }
    
    /// <summary>Value and first derivative of order n of JacobiP.</summary>
    public static DerivativeF32 JacobiPWithDerivative(nuint n, float alpha, float beta, float x)
    {
        NativeError e; float v; float d;
        int status = Native.jacobi_p_with_derivative_f32(n, alpha, beta, x, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }
    
    /// <summary>Values of orders 0 to len-1 of JacobiP.</summary>
    public static float[] JacobiPAll(float alpha, float beta, float x, int len)
    {
        var r = new float[len]; NativeError e; int status;
        fixed (float* p = r) { status = Native.jacobi_p_all_f32(alpha, beta, x, p, (nuint)len, &e); }
        Check(status, &e);
        return r;
    }
    
    /// <summary>Sum of the Chebyshev series with the given coefficients at x.</summary>
    public static float ChebyshevSeries(ReadOnlySpan<float> coeffs, float x)
    {
        NativeError e; float v; int status;
        fixed (float* p = coeffs) { status = Native.chebyshev_series_f32(p, (nuint)coeffs.Length, x, &v, &e); }
        Check(status, &e);
        return v;
    }
    
    /// <summary>Sum of the Legendre series with the given coefficients at x.</summary>
    public static float LegendreSeries(ReadOnlySpan<float> coeffs, float x)
    {
        NativeError e; float v; int status;
        fixed (float* p = coeffs) { status = Native.legendre_series_f32(p, (nuint)coeffs.Length, x, &v, &e); }
        Check(status, &e);
        return v;
    }
    
    /// <summary>Checks the parameters of a family.</summary>
    public static void FamilyCheck(Family family, float a, float b)
    {
        NativeError e;
        int status = Native.family_check_f32((int)family, a, b, &e);
        Check(status, &e);
    }
    
    /// <summary>Support endpoints of a family.</summary>
    public static SupportF32 FamilySupport(Family family, float a, float b)
    {
        float lo; float hi;
        int status = Native.family_support_f32((int)family, a, b, &lo, &hi);
        CheckPlain(status);
        return new SupportF32(lo, hi);
    }
    
    /// <summary>True when the family is symmetric.</summary>
    public static bool FamilyIsSymmetric(Family family, float a, float b)
    {
        int v;
        int status = Native.family_is_symmetric_f32((int)family, a, b, &v);
        CheckPlain(status);
        return v != 0;
    }
    
    /// <summary>Monic recurrence pair at k.</summary>
    public static RecurrencePairF32 RecurrenceCoefficients(Family family, float a, float b, nuint k)
    {
        NativeError e; float al; float be;
        int status = Native.recurrence_coefficients_f32((int)family, a, b, k, &al, &be, &e);
        Check(status, &e);
        return new RecurrencePairF32(al, be);
    }
    
    /// <summary>Monic recurrence pairs for orders 0 to len-1.</summary>
    public static MonicPairsF32 RecurrenceTable(Family family, float a, float b, int len)
    {
        var al = new float[len]; var be = new float[len]; NativeError e; int status;
        fixed (float* pa = al) fixed (float* pb = be) { status = Native.recurrence_table_f32((int)family, a, b, pa, pb, (nuint)len, &e); }
        Check(status, &e);
        return new MonicPairsF32(al, be);
    }
    
    /// <summary>Nodes and weights of the Legendre rule with n nodes.</summary>
    public static RuleF32 GaussLegendreF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        fixed (float* pn = nd) fixed (float* pw = w) { status = Native.gauss_legendre_f32(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the ChebyshevT rule with n nodes.</summary>
    public static RuleF32 GaussChebyshevTF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        fixed (float* pn = nd) fixed (float* pw = w) { status = Native.gauss_chebyshev_t_f32(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the ChebyshevU rule with n nodes.</summary>
    public static RuleF32 GaussChebyshevUF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        fixed (float* pn = nd) fixed (float* pw = w) { status = Native.gauss_chebyshev_u_f32(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the LobattoLegendre rule with n nodes.</summary>
    public static RuleF32 GaussLobattoLegendreF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        fixed (float* pn = nd) fixed (float* pw = w) { status = Native.gauss_lobatto_legendre_f32(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the RadauLegendre rule with n nodes.</summary>
    public static RuleF32 GaussRadauLegendreF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        fixed (float* pn = nd) fixed (float* pw = w) { status = Native.gauss_radau_legendre_f32(pn, pw, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the Hermite rule with n nodes.</summary>
    public static RuleF32 GaussHermiteF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_hermite_f32(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the HermiteE rule with n nodes.</summary>
    public static RuleF32 GaussHermiteEF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_hermite_e_f32(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the Laguerre rule with n nodes.</summary>
    public static RuleF32 GaussLaguerreF32(int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_laguerre_f32(pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the GenLaguerre rule with n nodes.</summary>
    public static RuleF32 GaussGenLaguerre(float alpha, int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_gen_laguerre_f32(alpha, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the Gegenbauer rule with n nodes.</summary>
    public static RuleF32 GaussGegenbauer(float lambda, int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_gegenbauer_f32(lambda, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Nodes and weights of the Jacobi rule with n nodes.</summary>
    public static RuleF32 GaussJacobi(float alpha, float beta, int n)
    {
        var nd = new float[n]; var w = new float[n]; NativeError e; int status;
        var work = new float[n];
        fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_jacobi_f32(alpha, beta, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Gauss rule from monic recurrence coefficients.</summary>
    public static RuleF32 GaussFromRecurrence(ReadOnlySpan<float> alpha, ReadOnlySpan<float> beta)
    {
        SameLength(alpha.Length, beta.Length, "beta");
        int n = alpha.Length;
        var nd = new float[n]; var w = new float[n]; var work = new float[n]; NativeError e; int status;
        fixed (float* pa = alpha) fixed (float* pb = beta) fixed (float* pn = nd) fixed (float* pw = w) fixed (float* pk = work) { status = Native.gauss_from_recurrence_f32(pa, pb, pn, pw, pk, (nuint)n, &e); }
        Check(status, &e);
        return new RuleF32(nd, w);
    }
    
    /// <summary>Stieltjes monic pairs (m of them) from nodes and weights.</summary>
    public static MonicPairsF32 Stieltjes(ReadOnlySpan<float> nodes, ReadOnlySpan<float> weights, int m)
    {
        SameLength(nodes.Length, weights.Length, "weights");
        var al = new float[m]; var be = new float[m]; var work = new float[2 * nodes.Length]; NativeError e; int status;
        fixed (float* pn = nodes) fixed (float* pw = weights) fixed (float* pa = al) fixed (float* pb = be) fixed (float* pk = work) { status = Native.stieltjes_f32(pn, pw, (nuint)nodes.Length, pa, pb, (nuint)m, pk, &e); }
        Check(status, &e);
        return new MonicPairsF32(al, be);
    }
    
    /// <summary>Lanczos monic pairs (m of them) from nodes and weights.</summary>
    public static MonicPairsF32 Lanczos(ReadOnlySpan<float> nodes, ReadOnlySpan<float> weights, int m)
    {
        SameLength(nodes.Length, weights.Length, "weights");
        var al = new float[m]; var be = new float[m]; var work = new float[2 * nodes.Length]; NativeError e; int status;
        fixed (float* pn = nodes) fixed (float* pw = weights) fixed (float* pa = al) fixed (float* pb = be) fixed (float* pk = work) { status = Native.lanczos_f32(pn, pw, (nuint)nodes.Length, pa, pb, (nuint)m, pk, &e); }
        Check(status, &e);
        return new MonicPairsF32(al, be);
    }
    
    /// <summary>The version string of the core library.</summary>
    public static string Version() => System.Runtime.InteropServices.Marshal.PtrToStringUTF8(Native.version()) ?? string.Empty;

    /// <summary>The largest supported polynomial order.</summary>
    public static nuint MaxOrder() => Native.max_order();

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static double AssocLegendreP(nuint l, nuint m, double x, Phase phase)
    {
        NativeError e; double v;
        int status = Native.assoc_legendre_p(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static Derivative AssocLegendrePWithDtheta(nuint l, nuint m, double theta, Phase phase)
    {
        NativeError e; double v; double d;
        int status = Native.assoc_legendre_p_with_dtheta(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static double[] AssocLegendrePAll(int lmax, double x, Phase phase)
    {
        var r = new double[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (double* p = r) { status = Native.assoc_legendre_p_all((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static double AssocLegendrePOrthonormal(nuint l, nuint m, double x, Phase phase)
    {
        NativeError e; double v;
        int status = Native.assoc_legendre_p_orthonormal(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static Derivative AssocLegendrePOrthonormalWithDtheta(nuint l, nuint m, double theta, Phase phase)
    {
        NativeError e; double v; double d;
        int status = Native.assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static double[] AssocLegendrePOrthonormalAll(int lmax, double x, Phase phase)
    {
        var r = new double[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (double* p = r) { status = Native.assoc_legendre_p_orthonormal_all((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static double AssocLegendrePSchmidt(nuint l, nuint m, double x, Phase phase)
    {
        NativeError e; double v;
        int status = Native.assoc_legendre_p_schmidt(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static Derivative AssocLegendrePSchmidtWithDtheta(nuint l, nuint m, double theta, Phase phase)
    {
        NativeError e; double v; double d;
        int status = Native.assoc_legendre_p_schmidt_with_dtheta(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static double[] AssocLegendrePSchmidtAll(int lmax, double x, Phase phase)
    {
        var r = new double[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (double* p = r) { status = Native.assoc_legendre_p_schmidt_all((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Complex spherical harmonic of degree l and order m.</summary>
    public static SphericalValue ComplexSphericalHarmonic(nuint l, nint m, double theta, double phi, Phase phase)
    {
        NativeError e; double re; double im;
        int status = Native.complex_spherical_harmonic(l, m, theta, phi, (int)phase, &re, &im, &e);
        Check(status, &e);
        return new SphericalValue(re, im);
    }

    /// <summary>Real spherical harmonic of degree l and order m.</summary>
    public static double RealSphericalHarmonic(nuint l, nint m, double theta, double phi, Phase phase)
    {
        NativeError e; double v;
        int status = Native.real_spherical_harmonic(l, m, theta, phi, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Radial Zernike polynomial R(n, m) at rho in [0, 1].</summary>
    public static double ZernikeRadial(nuint n, nint m, double rho)
    {
        NativeError e; double v;
        int status = Native.zernike_radial(n, m, rho, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Radial Zernike polynomial and its derivative in rho.</summary>
    public static Derivative ZernikeRadialWithDerivative(nuint n, nint m, double rho)
    {
        NativeError e; double v; double d;
        int status = Native.zernike_radial_with_derivative(n, m, rho, &v, &d, &e);
        Check(status, &e);
        return new Derivative(v, d);
    }

    /// <summary>Zernike polynomial at polar (rho, theta).</summary>
    public static double Zernike(nuint n, nint m, double rho, double theta, ZernikeNorm norm)
    {
        NativeError e; double v;
        int status = Native.zernike(n, m, rho, theta, (int)norm, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Zernike polynomial and its Cartesian gradient at (x, y).</summary>
    public static Gradient ZernikeWithGradient(nuint n, nint m, double x, double y, ZernikeNorm norm)
    {
        NativeError e; double v; double dx; double dy;
        int status = Native.zernike_with_gradient(n, m, x, y, (int)norm, &v, &dx, &dy, &e);
        Check(status, &e);
        return new Gradient(v, dx, dy);
    }

    /// <summary>Wavefront sum of the terms of coeffs at polar (rho, theta).</summary>
    public static double ZernikeWavefront(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm, double rho, double theta)
    {
        NativeError e; double v; int status;
        fixed (double* c = coeffs) { status = Native.zernike_wavefront(c, (nuint)coeffs.Length, (int)order, (int)norm, rho, theta, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Wavefront sum and its Cartesian gradient at (x, y).</summary>
    public static Gradient ZernikeWavefrontWithGradient(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm, double x, double y)
    {
        NativeError e; double v; double dx; double dy; int status;
        fixed (double* c = coeffs) { status = Native.zernike_wavefront_with_gradient(c, (nuint)coeffs.Length, (int)order, (int)norm, x, y, &v, &dx, &dy, &e); }
        Check(status, &e);
        return new Gradient(v, dx, dy);
    }

    /// <summary>Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).</summary>
    public static double[] ZernikeFit(ZernikeOrder order, ZernikeNorm norm, ReadOnlySpan<double> xs, ReadOnlySpan<double> ys, ReadOnlySpan<double> values, int ncoeffs)
    {
        var r = new double[ncoeffs]; var work = new double[(ncoeffs + 1) * (ncoeffs + 1)]; NativeError e; int status;
        fixed (double* px = xs) fixed (double* py = ys) fixed (double* pv = values) fixed (double* pc = r) fixed (double* pw = work)
        {
            status = Native.zernike_fit((int)order, (int)norm, px, py, pv, (nuint)values.Length, pc, (nuint)ncoeffs, pw, (nuint)work.Length, &e);
        }
        Check(status, &e);
        return r;
    }

    /// <summary>Rms wavefront error of the coefficients, piston left out.</summary>
    public static double ZernikeRms(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm)
    {
        NativeError e; double v; int status;
        fixed (double* c = coeffs) { status = Native.zernike_rms(c, (nuint)coeffs.Length, (int)order, (int)norm, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Rms wavefront error of the coefficients, piston kept.</summary>
    public static double ZernikeRmsTotal(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm)
    {
        NativeError e; double v; int status;
        fixed (double* c = coeffs) { status = Native.zernike_rms_total(c, (nuint)coeffs.Length, (int)order, (int)norm, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static float AssocLegendreP(nuint l, nuint m, float x, Phase phase)
    {
        NativeError e; float v;
        int status = Native.assoc_legendre_p_f32(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static DerivativeF32 AssocLegendrePWithDtheta(nuint l, nuint m, float theta, Phase phase)
    {
        NativeError e; float v; float d;
        int status = Native.assoc_legendre_p_with_dtheta_f32(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static float[] AssocLegendrePAll(int lmax, float x, Phase phase)
    {
        var r = new float[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (float* p = r) { status = Native.assoc_legendre_p_all_f32((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static float AssocLegendrePOrthonormal(nuint l, nuint m, float x, Phase phase)
    {
        NativeError e; float v;
        int status = Native.assoc_legendre_p_orthonormal_f32(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static DerivativeF32 AssocLegendrePOrthonormalWithDtheta(nuint l, nuint m, float theta, Phase phase)
    {
        NativeError e; float v; float d;
        int status = Native.assoc_legendre_p_orthonormal_with_dtheta_f32(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static float[] AssocLegendrePOrthonormalAll(int lmax, float x, Phase phase)
    {
        var r = new float[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (float* p = r) { status = Native.assoc_legendre_p_orthonormal_all_f32((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Associated Legendre function of degree l and order m at x = cos(theta).</summary>
    public static float AssocLegendrePSchmidt(nuint l, nuint m, float x, Phase phase)
    {
        NativeError e; float v;
        int status = Native.assoc_legendre_p_schmidt_f32(l, m, x, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Associated Legendre function and its derivative in theta.</summary>
    public static DerivativeF32 AssocLegendrePSchmidtWithDtheta(nuint l, nuint m, float theta, Phase phase)
    {
        NativeError e; float v; float d;
        int status = Native.assoc_legendre_p_schmidt_with_dtheta_f32(l, m, theta, (int)phase, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }

    /// <summary>Table of degrees 0 to lmax; the item (l, m) is at l*(l+1)/2+m.</summary>
    public static float[] AssocLegendrePSchmidtAll(int lmax, float x, Phase phase)
    {
        var r = new float[(lmax + 1) * (lmax + 2) / 2]; NativeError e; int status;
        fixed (float* p = r) { status = Native.assoc_legendre_p_schmidt_all_f32((nuint)lmax, x, (int)phase, p, (nuint)r.Length, &e); }
        Check(status, &e);
        return r;
    }

    /// <summary>Complex spherical harmonic of degree l and order m.</summary>
    public static SphericalF32Value ComplexSphericalHarmonic(nuint l, nint m, float theta, float phi, Phase phase)
    {
        NativeError e; float re; float im;
        int status = Native.complex_spherical_harmonic_f32(l, m, theta, phi, (int)phase, &re, &im, &e);
        Check(status, &e);
        return new SphericalF32Value(re, im);
    }

    /// <summary>Real spherical harmonic of degree l and order m.</summary>
    public static float RealSphericalHarmonic(nuint l, nint m, float theta, float phi, Phase phase)
    {
        NativeError e; float v;
        int status = Native.real_spherical_harmonic_f32(l, m, theta, phi, (int)phase, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Radial Zernike polynomial R(n, m) at rho in [0, 1].</summary>
    public static float ZernikeRadial(nuint n, nint m, float rho)
    {
        NativeError e; float v;
        int status = Native.zernike_radial_f32(n, m, rho, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Radial Zernike polynomial and its derivative in rho.</summary>
    public static DerivativeF32 ZernikeRadialWithDerivative(nuint n, nint m, float rho)
    {
        NativeError e; float v; float d;
        int status = Native.zernike_radial_with_derivative_f32(n, m, rho, &v, &d, &e);
        Check(status, &e);
        return new DerivativeF32(v, d);
    }

    /// <summary>Zernike polynomial at polar (rho, theta).</summary>
    public static float Zernike(nuint n, nint m, float rho, float theta, ZernikeNorm norm)
    {
        NativeError e; float v;
        int status = Native.zernike_f32(n, m, rho, theta, (int)norm, &v, &e);
        Check(status, &e);
        return v;
    }

    /// <summary>Zernike polynomial and its Cartesian gradient at (x, y).</summary>
    public static GradientF32 ZernikeWithGradient(nuint n, nint m, float x, float y, ZernikeNorm norm)
    {
        NativeError e; float v; float dx; float dy;
        int status = Native.zernike_with_gradient_f32(n, m, x, y, (int)norm, &v, &dx, &dy, &e);
        Check(status, &e);
        return new GradientF32(v, dx, dy);
    }

    /// <summary>Wavefront sum of the terms of coeffs at polar (rho, theta).</summary>
    public static float ZernikeWavefront(ReadOnlySpan<float> coeffs, ZernikeOrder order, ZernikeNorm norm, float rho, float theta)
    {
        NativeError e; float v; int status;
        fixed (float* c = coeffs) { status = Native.zernike_wavefront_f32(c, (nuint)coeffs.Length, (int)order, (int)norm, rho, theta, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Wavefront sum and its Cartesian gradient at (x, y).</summary>
    public static GradientF32 ZernikeWavefrontWithGradient(ReadOnlySpan<float> coeffs, ZernikeOrder order, ZernikeNorm norm, float x, float y)
    {
        NativeError e; float v; float dx; float dy; int status;
        fixed (float* c = coeffs) { status = Native.zernike_wavefront_with_gradient_f32(c, (nuint)coeffs.Length, (int)order, (int)norm, x, y, &v, &dx, &dy, &e); }
        Check(status, &e);
        return new GradientF32(v, dx, dy);
    }

    /// <summary>Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).</summary>
    public static float[] ZernikeFit(ZernikeOrder order, ZernikeNorm norm, ReadOnlySpan<float> xs, ReadOnlySpan<float> ys, ReadOnlySpan<float> values, int ncoeffs)
    {
        var r = new float[ncoeffs]; var work = new float[(ncoeffs + 1) * (ncoeffs + 1)]; NativeError e; int status;
        fixed (float* px = xs) fixed (float* py = ys) fixed (float* pv = values) fixed (float* pc = r) fixed (float* pw = work)
        {
            status = Native.zernike_fit_f32((int)order, (int)norm, px, py, pv, (nuint)values.Length, pc, (nuint)ncoeffs, pw, (nuint)work.Length, &e);
        }
        Check(status, &e);
        return r;
    }

    /// <summary>Rms wavefront error of the coefficients, piston left out.</summary>
    public static float ZernikeRms(ReadOnlySpan<float> coeffs, ZernikeOrder order, ZernikeNorm norm)
    {
        NativeError e; float v; int status;
        fixed (float* c = coeffs) { status = Native.zernike_rms_f32(c, (nuint)coeffs.Length, (int)order, (int)norm, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Rms wavefront error of the coefficients, piston kept.</summary>
    public static float ZernikeRmsTotal(ReadOnlySpan<float> coeffs, ZernikeOrder order, ZernikeNorm norm)
    {
        NativeError e; float v; int status;
        fixed (float* c = coeffs) { status = Native.zernike_rms_total_f32(c, (nuint)coeffs.Length, (int)order, (int)norm, &v, &e); }
        Check(status, &e);
        return v;
    }

    /// <summary>Length of the work buffer of the fit, (ncoeffs + 1)^2.</summary>
    public static nuint ZernikeFitWorkLen(nuint ncoeffs) => Native.zernike_fit_work_len(ncoeffs);

    /// <summary>Converts the Osa index j to (n, m).</summary>
    public static ZernikeIndex ZernikeOsaToNm(nuint j)
    {
        NativeError e; nuint n; nint m;
        int status = Native.zernike_osa_to_nm(j, &n, &m, &e);
        Check(status, &e);
        return new ZernikeIndex(n, m);
    }

    /// <summary>Converts (n, m) to the Osa index j.</summary>
    public static nuint ZernikeNmToOsa(nuint n, nint m)
    {
        NativeError e; nuint j;
        int status = Native.zernike_nm_to_osa(n, m, &j, &e);
        Check(status, &e);
        return j;
    }

    /// <summary>Converts the Noll index j to (n, m).</summary>
    public static ZernikeIndex ZernikeNollToNm(nuint j)
    {
        NativeError e; nuint n; nint m;
        int status = Native.zernike_noll_to_nm(j, &n, &m, &e);
        Check(status, &e);
        return new ZernikeIndex(n, m);
    }

    /// <summary>Converts (n, m) to the Noll index j.</summary>
    public static nuint ZernikeNmToNoll(nuint n, nint m)
    {
        NativeError e; nuint j;
        int status = Native.zernike_nm_to_noll(n, m, &j, &e);
        Check(status, &e);
        return j;
    }

    private static void Check(int status, NativeError* e)
    {
        if (status != 0) { throw OrthopolyException.FromNative(status, e); }
    }

    private static void SameLength(int expected, int found, string name)
    {
        if (expected != found) { throw new OrthopolyException(ErrorKind.LengthMismatch, (ulong)found, (ulong)expected, name, "length differs"); }
    }

    private static void CheckPlain(int status)
    {
        if (status != 0) { throw OrthopolyException.FromNative(status, null); }
    }
}
