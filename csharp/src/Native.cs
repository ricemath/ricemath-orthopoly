// Declarations of the C functions (source-generated P/Invoke).
using System.Runtime.InteropServices;

namespace RiceMath.Orthopoly;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_orthopoly_capi";

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l(nuint n, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_f32(nuint n, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_with_derivative(nuint n, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_with_derivative_f32(nuint n, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_all(double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_all_f32(float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l(nuint n, double alpha, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_f32(nuint n, float alpha, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_with_derivative(nuint n, double alpha, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_with_derivative_f32(nuint n, float alpha, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_all(double alpha, double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_all_f32(float alpha, float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c(nuint n, double lambda_, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_f32(nuint n, float lambda_, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_with_derivative(nuint n, double lambda_, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_with_derivative_f32(nuint n, float lambda_, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_all(double lambda_, double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_all_f32(float lambda_, float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p(nuint n, double alpha, double beta, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_f32(nuint n, float alpha, float beta, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_with_derivative(nuint n, double alpha, double beta, double x, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_with_derivative_f32(nuint n, float alpha, float beta, float x, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_all(double alpha, double beta, double x, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_all_f32(float alpha, float beta, float x, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_check")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_check(int family, double a, double b, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_check_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_check_f32(int family, float a, float b, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_support")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_support(int family, double a, double b, double* lo, double* hi);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_support_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_support_f32(int family, float a, float b, float* lo, float* hi);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_is_symmetric")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_is_symmetric(int family, double a, double b, int* out_);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_family_is_symmetric_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int family_is_symmetric_f32(int family, float a, float b, int* out_);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_recurrence_coefficients")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int recurrence_coefficients(int family, double a, double b, nuint k, double* alpha, double* beta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_recurrence_coefficients_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int recurrence_coefficients_f32(int family, float a, float b, nuint k, float* alpha, float* beta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_recurrence_table")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int recurrence_table(int family, double a, double b, double* alpha, double* beta, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_recurrence_table_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int recurrence_table_f32(int family, float a, float b, float* alpha, float* beta, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_series")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_series(double* coeffs, nuint len, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_series_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_series_f32(float* coeffs, nuint len, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_series")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_series(double* coeffs, nuint len, double x, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_series_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_series_f32(float* coeffs, nuint len, float x, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_legendre")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_legendre(double* nodes, double* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_legendre_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_legendre_f32(float* nodes, float* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_chebyshev_t")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_chebyshev_t(double* nodes, double* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_chebyshev_t_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_chebyshev_t_f32(float* nodes, float* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_chebyshev_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_chebyshev_u(double* nodes, double* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_chebyshev_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_chebyshev_u_f32(float* nodes, float* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_lobatto_legendre")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_lobatto_legendre(double* nodes, double* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_lobatto_legendre_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_lobatto_legendre_f32(float* nodes, float* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_radau_legendre")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_radau_legendre(double* nodes, double* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_radau_legendre_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_radau_legendre_f32(float* nodes, float* weights, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_hermite")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_hermite(double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_hermite_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_hermite_f32(float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_hermite_e")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_hermite_e(double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_hermite_e_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_hermite_e_f32(float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_laguerre")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_laguerre(double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_laguerre_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_laguerre_f32(float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_gen_laguerre")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_gen_laguerre(double alpha, double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_gen_laguerre_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_gen_laguerre_f32(float alpha, float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_gegenbauer")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_gegenbauer(double lambda_, double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_gegenbauer_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_gegenbauer_f32(float lambda_, float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_jacobi")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_jacobi(double alpha, double beta, double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_jacobi_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_jacobi_f32(float alpha, float beta, float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_from_recurrence")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_from_recurrence(double* alpha, double* beta, double* nodes, double* weights, double* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gauss_from_recurrence_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gauss_from_recurrence_f32(float* alpha, float* beta, float* nodes, float* weights, float* work, nuint n, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_stieltjes")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int stieltjes(double* nodes, double* weights, nuint n, double* alpha, double* beta, nuint m, double* work, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_stieltjes_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int stieltjes_f32(float* nodes, float* weights, nuint n, float* alpha, float* beta, nuint m, float* work, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_lanczos")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int lanczos(double* nodes, double* weights, nuint n, double* alpha, double* beta, nuint m, double* work, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_lanczos_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int lanczos_f32(float* nodes, float* weights, nuint n, float* alpha, float* beta, nuint m, float* work, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_status_name")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nint status_name(int status);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nint version();

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_max_order")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nuint max_order();

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p(nuint l, nuint m, double x, int phase, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_f32(nuint l, nuint m, float x, int phase, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_with_dtheta")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_with_dtheta(nuint l, nuint m, double theta, int phase, double* value, double* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_with_dtheta_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_with_dtheta_f32(nuint l, nuint m, float theta, int phase, float* value, float* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_all(nuint lmax, double x, int phase, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_all_f32(nuint lmax, float x, int phase, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal(nuint l, nuint m, double x, int phase, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal_f32(nuint l, nuint m, float x, int phase, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal_with_dtheta(nuint l, nuint m, double theta, int phase, double* value, double* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal_with_dtheta_f32(nuint l, nuint m, float theta, int phase, float* value, float* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal_all(nuint lmax, double x, int phase, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_orthonormal_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_orthonormal_all_f32(nuint lmax, float x, int phase, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt(nuint l, nuint m, double x, int phase, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt_f32(nuint l, nuint m, float x, int phase, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt_with_dtheta(nuint l, nuint m, double theta, int phase, double* value, double* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt_with_dtheta_f32(nuint l, nuint m, float theta, int phase, float* value, float* dtheta, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt_all")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt_all(nuint lmax, double x, int phase, double* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_assoc_legendre_p_schmidt_all_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int assoc_legendre_p_schmidt_all_f32(nuint lmax, float x, int phase, float* out_, nuint len, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_complex_spherical_harmonic")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int complex_spherical_harmonic(nuint l, nint m, double theta, double phi, int phase, double* re, double* im, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_complex_spherical_harmonic_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int complex_spherical_harmonic_f32(nuint l, nint m, float theta, float phi, int phase, float* re, float* im, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_real_spherical_harmonic")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int real_spherical_harmonic(nuint l, nint m, double theta, double phi, int phase, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_real_spherical_harmonic_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int real_spherical_harmonic_f32(nuint l, nint m, float theta, float phi, int phase, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_radial")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_radial(nuint n, nint m, double rho, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_radial_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_radial_f32(nuint n, nint m, float rho, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_radial_with_derivative")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_radial_with_derivative(nuint n, nint m, double rho, double* value, double* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_radial_with_derivative_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_radial_with_derivative_f32(nuint n, nint m, float rho, float* value, float* derivative, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike(nuint n, nint m, double rho, double theta, int norm, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_f32(nuint n, nint m, float rho, float theta, int norm, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_with_gradient")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_with_gradient(nuint n, nint m, double x, double y, int norm, double* value, double* dx, double* dy, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_with_gradient_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_with_gradient_f32(nuint n, nint m, float x, float y, int norm, float* value, float* dx, float* dy, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_wavefront")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_wavefront(double* coeffs, nuint ncoeffs, int order, int norm, double rho, double theta, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_wavefront_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_wavefront_f32(float* coeffs, nuint ncoeffs, int order, int norm, float rho, float theta, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_wavefront_with_gradient")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_wavefront_with_gradient(double* coeffs, nuint ncoeffs, int order, int norm, double x, double y, double* value, double* dx, double* dy, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_wavefront_with_gradient_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_wavefront_with_gradient_f32(float* coeffs, nuint ncoeffs, int order, int norm, float x, float y, float* value, float* dx, float* dy, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_fit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_fit(int order, int norm, double* xs, double* ys, double* values, nuint npoints, double* coeffs, nuint ncoeffs, double* work, nuint nwork, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_fit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_fit_f32(int order, int norm, float* xs, float* ys, float* values, nuint npoints, float* coeffs, nuint ncoeffs, float* work, nuint nwork, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_rms")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_rms(double* coeffs, nuint ncoeffs, int order, int norm, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_rms_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_rms_f32(float* coeffs, nuint ncoeffs, int order, int norm, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_rms_total")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_rms_total(double* coeffs, nuint ncoeffs, int order, int norm, double* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_rms_total_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_rms_total_f32(float* coeffs, nuint ncoeffs, int order, int norm, float* out_, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_fit_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nuint zernike_fit_work_len(nuint ncoeffs);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_osa_to_nm")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_osa_to_nm(nuint j, nuint* n, nint* m, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_noll_to_nm")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_noll_to_nm(nuint j, nuint* n, nint* m, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_nm_to_osa")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_nm_to_osa(nuint n, nint m, nuint* j, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_zernike_nm_to_noll")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int zernike_nm_to_noll(nuint n, nint m, nuint* j, NativeError* detail);
}
