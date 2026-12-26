// Types and helpers of the measured (uncertain) calls. The plain calls do not use them.
using System.Globalization;

namespace RiceMath.Orthopoly;

/// <summary>A measured number: a value and its standard deviation (same unit as the value).</summary>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: the standard deviation is 0.</summary>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    public Measured Check()
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new OrthopolyException(ErrorKind.BadStdDev, 0, 0, "std_dev", "std_dev must be finite and not negative");
        }
        return this;
    }
}

/// <summary>One output of a measured call: value, standard deviation, gradient and warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double _value;
    private readonly double _stdDev;
    private readonly double[] _gradient;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string reason, string input)
    {
        _value = value;
        _stdDev = stdDev;
        _gradient = gradient;
        Warnings = warnings;
        Reason = reason;
        Input = input;
    }

    /// <summary>False when the output is unavailable (a jump or a corner that is too large); see <see cref="Reason"/>.</summary>
    public bool IsAvailable => Reason.Length == 0;

    /// <summary>The warnings (near_limit); each names the input. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The reason that the output is unavailable; empty when it is available.</summary>
    public string Reason { get; }

    internal string Input { get; }

    /// <summary>The value; it has the same bits as the plain result. Throws when the output is unavailable.</summary>
    public double Value => Need(_value);

    /// <summary>The standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => Need(_stdDev);

    /// <summary>The partial derivatives, in the order of the inputs. Throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient => Need(_gradient);

    private T Need<T>(T x) => IsAvailable ? x : throw new OrthopolyException(ErrorKind.Unavailable, 0, 0, Input, Reason);

    /// <inheritdoc/>
    public override string ToString()
    {
        if (!IsAvailable) { return "unavailable: " + Reason; }
        string text = string.Create(CultureInfo.InvariantCulture, $"{_value:R} +/- {_stdDev:R}");
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }
}

/// <summary>A measured value and a measured first derivative.</summary>
public sealed record MeasuredDerivative(MeasuredResult Value, MeasuredResult Slope);

/// <summary>The measured monic recurrence pair alpha and beta.</summary>
public sealed record MeasuredRecurrence(MeasuredResult Alpha, MeasuredResult Beta);

public static unsafe partial class Orthopoly
{
    private static (double[] Value, double[] StdDev) Pack(params Measured[] m)
    {
        var v = new double[m.Length];
        var s = new double[m.Length];
        for (int i = 0; i < m.Length; i++) { v[i] = m[i].Value; s[i] = m[i].Check().StdDev; }
        return (v, s);
    }

    private static void CheckShapes(string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        SameLength(names.Length, value.Length, "value");
        SameLength(names.Length, stdDev.Length, "std_dev");
        if (corr.Length != 0) { SameLength(names.Length * names.Length, corr.Length, "corr"); }
    }

    private static MeasuredResult One(delegate*<nuint, double*, double*, double*, double*, double*, uint*, double*, NativeError*, int> f,
        nuint n, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        CheckShapes(names, value, stdDev, corr);
        double ov, os; uint on; NativeError e; int status;
        var g = new double[names.Length];
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = g) { status = f(n, pv, ps, pc, &ov, &os, &on, pg, &e); }
        Check(status, &e);
        return Build(ov, os, on, g, names);
    }

    private static MeasuredDerivative Two(delegate*<nuint, double*, double*, double*, double*, double*, uint*, double*, NativeError*, int> f,
        nuint n, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        CheckShapes(names, value, stdDev, corr);
        var (a, b) = Run2(f, n, names, value, stdDev, corr);
        return new MeasuredDerivative(a, b);
    }

    private static (MeasuredResult, MeasuredResult) Run2(delegate*<nuint, double*, double*, double*, double*, double*, uint*, double*, NativeError*, int> f,
        nuint n, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        double* ov = stackalloc double[2]; double* os = stackalloc double[2]; uint* on = stackalloc uint[2]; NativeError e; int status;
        var g = new double[2 * names.Length];
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = g) { status = f(n, pv, ps, pc, ov, os, on, pg, &e); }
        Check(status, &e);
        return (Build(ov[0], os[0], on[0], g[..names.Length], names), Build(ov[1], os[1], on[1], g[names.Length..], names));
    }

    private static MeasuredResult Build(double value, double stdDev, uint note, double[] gradient, string[] names)
    {
        uint kind = note & 0xff;
        int index = (int)(note >> 8) - 1;
        string input = index >= 0 && index < names.Length ? names[index] : string.Empty;
        if (kind == 0) { return new MeasuredResult(value, stdDev, gradient, Array.Empty<string>(), string.Empty, string.Empty); }
        string text = System.Runtime.InteropServices.Marshal.PtrToStringUTF8((nint)Native.note_text(note)) ?? string.Empty;
        string full = input.Length > 0 ? $"{text} (input {input})" : text;
        return kind == 2
            ? new MeasuredResult(value, stdDev, gradient, Array.Empty<string>(), full, input)
            : new MeasuredResult(value, stdDev, gradient, new[] { full }, string.Empty, string.Empty);
    }

    /// <summary>Recurrence coefficients alpha_k and beta_k for measured family parameters a and b.</summary>
    public static MeasuredRecurrence RecurrenceCoefficients(Family family, Measured a, Measured b, nuint k)
    {
        var (v, s) = Pack(a, b);
        return RecurrenceCoefficientsPropagate(family, k, v, s);
    }

    /// <summary>Same as the measured overload with spans and an optional row-major correlation matrix.</summary>
    public static MeasuredRecurrence RecurrenceCoefficientsPropagate(Family family, nuint k, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        var names = new[] { "a", "b" };
        CheckShapes(names, value, stdDev, corr);
        double* ov = stackalloc double[2]; double* os = stackalloc double[2]; uint* on = stackalloc uint[2]; NativeError e; int status;
        var g = new double[4];
        fixed (double* pv = value, ps = stdDev, pc = corr, pg = g) { status = Native.recurrence_coefficients_propagate((int)family, k, pv, ps, pc, ov, os, on, pg, &e); }
        Check(status, &e);
        return new MeasuredRecurrence(Build(ov[0], os[0], on[0], g[..2], names), Build(ov[1], os[1], on[1], g[2..], names));
    }
}
