// Declarations of the C propagate functions (source-generated P/Invoke).
using System.Runtime.InteropServices;

namespace RiceMath.Orthopoly;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_legendre_p_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int legendre_p_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_t_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_t_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_chebyshev_u_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int chebyshev_u_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_h_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_h_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_hermite_he_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int hermite_he_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_laguerre_l_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int laguerre_l_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gen_laguerre_l_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gen_laguerre_l_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_gegenbauer_c_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int gegenbauer_c_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_jacobi_p_with_derivative_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int jacobi_p_with_derivative_propagate(nuint n, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_recurrence_coefficients_propagate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int recurrence_coefficients_propagate(int family, nuint k, double* value, double* std_dev, double* corr, double* out_value, double* out_std_dev, uint* out_note, double* out_grad, NativeError* detail);

    [LibraryImport(Library, EntryPoint = "rm_orthopoly_note_text")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial byte* note_text(uint note);
}
