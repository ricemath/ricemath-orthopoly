using System.Runtime.InteropServices;

namespace RiceMath.Orthopoly;

/// <summary>The family of orthogonal polynomials, for the family functions.</summary>
public enum Family
{
    /// <summary>Legendre P.</summary>
    Legendre = 0,
    /// <summary>Chebyshev T.</summary>
    ChebyshevT = 1,
    /// <summary>Chebyshev U.</summary>
    ChebyshevU = 2,
    /// <summary>Hermite H (physicists).</summary>
    HermiteH = 3,
    /// <summary>Hermite He (probabilists).</summary>
    HermiteHe = 4,
    /// <summary>Generalized Laguerre; <c>a</c> is alpha.</summary>
    Laguerre = 5,
    /// <summary>Gegenbauer; <c>a</c> is lambda.</summary>
    Gegenbauer = 6,
    /// <summary>Jacobi; <c>a</c> is alpha and <c>b</c> is beta.</summary>
    Jacobi = 7,
}

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input value is not valid.</summary>
    InvalidInput,
    /// <summary>The order is larger than the limit.</summary>
    OrderTooLarge,
    /// <summary>Two slices have different lengths.</summary>
    LengthMismatch,
    /// <summary>A slice is empty.</summary>
    EmptySlice,
    /// <summary>An iteration did not converge.</summary>
    NoConvergence,
    /// <summary>A required pointer was null.</summary>
    NullPointer,
    /// <summary>The C library caught a panic.</summary>
    Panic,
    /// <summary>The C library met an error that it does not know.</summary>
    UnknownError,
    /// <summary>The family is not known.</summary>
    UnknownFamily,
    /// <summary>A standard deviation is negative, infinite or NaN (the input name is std_dev).</summary>
    BadStdDev,
    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation,
    /// <summary>No output has a valid standard deviation, or the output that was read is unavailable.</summary>
    Unavailable,
}

/// <summary>The error of a call. It holds the kind and the fields of the error detail of the C library.</summary>
public sealed class OrthopolyException : Exception
{
    /// <summary>Makes an error from its parts.</summary>
    public OrthopolyException(ErrorKind kind, ulong value, ulong limit, string name, string reason)
        : base(Describe(kind, value, limit, name, reason))
    {
        Kind = kind;
        Value = value;
        Limit = limit;
        Name = name;
        Reason = reason;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The value that was found (a length, or an order).</summary>
    public ulong Value { get; }

    /// <summary>The limit, or the length that was expected.</summary>
    public ulong Limit { get; }

    /// <summary>The name of the input that caused the error; empty when there is none.</summary>
    public string Name { get; }

    /// <summary>The reason of the error; empty when there is none.</summary>
    public string Reason { get; }

    private static string Describe(ErrorKind kind, ulong value, ulong limit, string name, string reason)
    {
        var text = $"{kind}";
        if (name.Length > 0) { text += $" (input {name})"; }
        if (value != 0 || limit != 0) { text += $": value {value}, limit {limit}"; }
        if (reason.Length > 0) { text += $": {reason}"; }
        return text;
    }

    internal static ErrorKind KindOf(int status) => status switch
    {
        1 => ErrorKind.InvalidInput,
        2 => ErrorKind.OrderTooLarge,
        3 => ErrorKind.LengthMismatch,
        4 => ErrorKind.EmptySlice,
        5 => ErrorKind.NoConvergence,
        6 => ErrorKind.NullPointer,
        7 => ErrorKind.Panic,
        9 => ErrorKind.UnknownFamily,
        10 => ErrorKind.BadStdDev,
        11 => ErrorKind.BadCorrelation,
        12 => ErrorKind.Unavailable,
        _ => ErrorKind.UnknownError,
    };

    internal static unsafe OrthopolyException FromNative(int status, NativeError* e)
    {
        var kind = KindOf(status);
        if (e == null) { return new OrthopolyException(kind, 0, 0, string.Empty, string.Empty); }
        return new OrthopolyException(kind, e->Value, e->Limit, Text(e->Name, 20), Text(e->Reason, 64));
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0) { n++; }
        return System.Text.Encoding.UTF8.GetString(p, n);
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeError
{
    public ulong Value;
    public ulong Limit;
    public int Status;
    public fixed byte Name[20];
    public fixed byte Reason[64];
}

/// <summary>A value and its first derivative.</summary>
public readonly record struct Derivative(double Value, double Slope);

/// <summary>A value and its first derivative (single precision).</summary>
public readonly record struct DerivativeF32(float Value, float Slope);

/// <summary>One monic recurrence pair.</summary>
public readonly record struct RecurrencePair(double Alpha, double Beta);

/// <summary>One monic recurrence pair (single precision).</summary>
public readonly record struct RecurrencePairF32(float Alpha, float Beta);

/// <summary>The ends of the support of a family.</summary>
public readonly record struct Support(double Lo, double Hi);

/// <summary>The ends of the support of a family (single precision).</summary>
public readonly record struct SupportF32(float Lo, float Hi);

/// <summary>Nodes and weights of a quadrature rule.</summary>
public readonly record struct Rule(double[] Nodes, double[] Weights);

/// <summary>Nodes and weights of a quadrature rule (single precision).</summary>
public readonly record struct RuleF32(float[] Nodes, float[] Weights);

/// <summary>Monic recurrence pairs.</summary>
public readonly record struct MonicPairs(double[] Alpha, double[] Beta);

/// <summary>Monic recurrence pairs (single precision).</summary>
public readonly record struct MonicPairsF32(float[] Alpha, float[] Beta);

/// <summary>Sign convention of the associated Legendre functions and spherical harmonics.</summary>
public enum Phase
{
    /// <summary>With the Condon-Shortley phase (-1)^m.</summary>
    CondonShortley = 0,
    /// <summary>Without the Condon-Shortley phase.</summary>
    Omitted = 1,
}

/// <summary>Normalisation of the Zernike polynomials.</summary>
public enum ZernikeNorm
{
    /// <summary>Unit: the value is 1 at rho = 1, theta = 0 for m >= 0.</summary>
    Unit = 0,
    /// <summary>Orthonormal over the unit disc.</summary>
    Orthonormal = 1,
}

/// <summary>Order of the single index of the Zernike terms.</summary>
public enum ZernikeOrder
{
    /// <summary>OSA / ANSI index.</summary>
    Osa = 0,
    /// <summary>Noll index.</summary>
    Noll = 1,
}

/// <summary>A complex value.</summary>
public readonly record struct SphericalValue(double Re, double Im);

/// <summary>A complex value (single precision).</summary>
public readonly record struct SphericalF32Value(float Re, float Im);

/// <summary>A value and its Cartesian gradient.</summary>
public readonly record struct Gradient(double Value, double Dx, double Dy);

/// <summary>A value and its Cartesian gradient (single precision).</summary>
public readonly record struct GradientF32(float Value, float Dx, float Dy);

/// <summary>The radial degree n and the azimuthal order m of a Zernike term.</summary>
public readonly record struct ZernikeIndex(nuint N, nint M);
