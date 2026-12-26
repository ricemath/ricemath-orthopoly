using System.Globalization;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;
using RiceMath.Orthopoly;

// Console test program. Usage: Tests <transcript.tsv> <header.h> <README.md>
// It returns a non-zero exit code when a test fails.
internal static class Program
{
    private static int Main(string[] argv)
    {
        if (argv.Length != 3 && argv.Length != 4)
        {
            Console.Error.WriteLine("usage: Tests transcript.tsv header.h README.md [library]");
            return 2;
        }
        if (argv.Length == 4) { Environment.SetEnvironmentVariable("RICEMATH_ORTHOPOLY_LIB", Path.GetFullPath(argv[3])); }
        var failures = new List<string>();
        Run("coverage", () => Coverage.Run(argv[1], argv[2]), failures);
        Run("errors", Errors.Run, failures);
        Run("loader message", Errors.LoaderMessage, failures);
        Run("replay", () => Replay.Run(argv[0]), failures);
        Run("legendre and zernike fixtures", () => SpecialFixtures.Run(argv[1]), failures);
        Run("threads", () => Threads.Run(argv[0]), failures);
        Run("plain overloads", PlainOverloads.Run, failures);
        Run("measured reference", () => MeasuredReference.Run(Path.Combine(Path.GetDirectoryName(Path.GetFullPath(argv[2]))!, "../tests/data/uncertain_reference.tsv")), failures);
        Run("measured rules", MeasuredRules.Run, failures);
        Run("measured readme", () => MeasuredRules.Readme(argv[2]), failures);
        foreach (string f in failures) { Console.WriteLine("FAIL " + f); }
        Console.WriteLine(failures.Count == 0 ? "all tests passed" : failures.Count + " tests failed");
        return failures.Count == 0 ? 0 : 1;
    }

    private static void Run(string name, Func<string?> test, List<string> failures)
    {
        try
        {
            string? bad = test();
            Console.WriteLine((bad == null ? "ok   " : "FAIL ") + name);
            if (bad != null) { failures.Add(name + ": " + bad); }
        }
        catch (Exception e)
        {
            Console.WriteLine("FAIL " + name);
            failures.Add(name + ": " + e);
        }
    }
}

internal static class Names
{
    internal static string Pascal(string c) => string.Concat(c.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    internal static bool HasFloat(MethodInfo m) =>
        m.Name.EndsWith("F32", StringComparison.Ordinal) || m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(ReadOnlySpan<float>));

    internal static IEnumerable<MethodInfo> Candidates(string c, bool single)
    {
        string baseName = Pascal(c);
        return typeof(Orthopoly).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(m => (m.Name == baseName || (single && m.Name == baseName + "F32")) && HasFloat(m) == single && !m.GetParameters().Any(p => p.ParameterType == typeof(Measured)));
    }
}

// Given each function of the C header, the function has a C# method or a named reason in the README.
internal static class Coverage
{
    internal static string? Run(string headerPath, string readmePath)
    {
        string header = File.ReadAllText(headerPath);
        string readme = File.ReadAllText(readmePath);
        var missing = new List<string>();
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|size_t|const char \*)\s*rm_orthopoly_([a-z0-9_]+)\(", RegexOptions.Multiline))
        {
            count++;
            string c = m.Groups[1].Value;
            bool single = c.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = single ? c[..^4] : c;
            if (Names.Candidates(baseName, single).Any()) { continue; }
            if (!readme.Contains("`rm_orthopoly_" + c + "`", StringComparison.Ordinal)) { missing.Add(c); }
        }
        Console.WriteLine($"coverage: {count} functions, {missing.Count} without method or reason");
        return count < 60 || missing.Count > 0 ? "no method and no reason for: " + string.Join(", ", missing) : null;
    }
}

// Given input that the C library rejects, a C# exception names the error kind and its fields.
internal static class Errors
{
    internal static string? Run()
    {
        try { Orthopoly.LegendreP(3, double.NaN); return "no exception for NaN"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.InvalidInput) { }
        try { Orthopoly.LegendreP(Orthopoly.MaxOrder() + 1, 0.5); return "no exception for a large order"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.OrderTooLarge && e.Limit == Orthopoly.MaxOrder() && e.Name.Length > 0) { }
        try { Orthopoly.LegendrePAll(0.5, 0); return "no exception for length 0"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.EmptySlice) { }
        try { Orthopoly.GaussFromRecurrence(new double[] { 1, 2 }, new double[] { 1 }); return "no exception for a length mismatch"; }
        catch (OrthopolyException) { }
        catch (ArgumentException) { }
        if (Orthopoly.Version().Length == 0) { return "empty version"; }
        return Math.Abs(Orthopoly.LegendreP(2, 0.5) - (-0.125)) < 1e-15 ? null : "wrong value of P2(0.5)";
    }

    internal static string? LoaderMessage()
    {
        string text = Loader.Missing("test").Message;
        return text.Contains("RICEMATH_ORTHOPOLY_LIB", StringComparison.Ordinal) && text.Contains("ricemath_orthopoly_capi", StringComparison.Ordinal)
            ? null : "the loader message does not name the variable and the file: " + text;
    }
}

// Given the results of the C library (a transcript made by the gate), each call through C# gives the same bits or the same error kind.
internal static class Replay
{
    private static double D(string h) => h == "nan" ? double.NaN : BitConverter.UInt64BitsToDouble(ulong.Parse(h, NumberStyles.HexNumber, CultureInfo.InvariantCulture));

    private static float F(string h) => h == "nan" ? float.NaN : BitConverter.UInt32BitsToSingle(uint.Parse(h, NumberStyles.HexNumber, CultureInfo.InvariantCulture));

    internal static string Hex(object v) => v switch
    {
        double d => double.IsNaN(d) ? "nan" : BitConverter.DoubleToUInt64Bits(d).ToString("x16", CultureInfo.InvariantCulture),
        float f => float.IsNaN(f) ? "nan" : BitConverter.SingleToUInt32Bits(f).ToString("x8", CultureInfo.InvariantCulture),
        _ => Convert.ToString(v, CultureInfo.InvariantCulture) ?? string.Empty,
    };

    private static string Arr(Array a)
    {
        var sb = new StringBuilder("a");
        for (int i = 0; i < a.Length; i++) { sb.Append(i == 0 ? "" : ",").Append(Hex(a.GetValue(i)!)); }
        return sb.ToString();
    }

    internal static string Format(object? v)
    {
        switch (v)
        {
            case null: return string.Empty;
            case bool b: return b ? "i1" : "i0";
            case Array a: return Arr(a);
            case ValueType when v.GetType().Namespace == "RiceMath.Orthopoly":
                return string.Join(" ", v.GetType().GetProperties().Where(p => p.GetIndexParameters().Length == 0 && p.Name != "EqualityContract")
                    .Select(p => p.GetValue(v) is Array x ? Arr(x) : "x" + Hex(p.GetValue(v)!)));
            default: return "x" + Hex(v);
        }
    }

    // One token is a letter and a body: i integer, x scalar, a array, other: family[:a[:b]].
    private static List<object> Args(string text, bool single)
    {
        var args = new List<object>();
        foreach (string token in text.Split(' '))
        {
            string body = token[1..];
            switch (token[0])
            {
                case 'i': args.Add(ulong.Parse(body, CultureInfo.InvariantCulture)); break;
                case 'x': args.Add(single ? (object)F(body) : D(body)); break;
                case 'a':
                    string[] parts = body.Length == 0 ? Array.Empty<string>() : body.Split(',');
                    args.Add(single ? (object)parts.Select(F).ToArray() : parts.Select(D).ToArray());
                    break;
                default:
                    string[] p = body.Split(':');
                    args.Add(Enum.Parse<Family>(p[0].Replace("_", "", StringComparison.Ordinal), true));
                    for (int i = 1; i <= 2; i++)
                    {
                        string? h = i < p.Length ? p[i] : null;
                        args.Add(single ? (object)(h == null ? 0f : F(h)) : (h == null ? 0.0 : D(h)));
                    }
                    break;
            }
        }
        return args;
    }

    private static object? CallSpan(string name, bool single, List<object> a)
    {
        if (single)
        {
            return name switch
            {
                "chebyshev_series" => Orthopoly.ChebyshevSeries((float[])a[0], (float)a[1]),
                "legendre_series" => Orthopoly.LegendreSeries((float[])a[0], (float)a[1]),
                "gauss_from_recurrence" => Orthopoly.GaussFromRecurrence((float[])a[0], (float[])a[1]),
                "stieltjes" => Orthopoly.Stieltjes((float[])a[0], (float[])a[1], (int)(ulong)a[2]),
                "lanczos" => Orthopoly.Lanczos((float[])a[0], (float[])a[1], (int)(ulong)a[2]),
                _ => throw new InvalidOperationException(name),
            };
        }
        return name switch
        {
            "chebyshev_series" => Orthopoly.ChebyshevSeries((double[])a[0], (double)a[1]),
            "legendre_series" => Orthopoly.LegendreSeries((double[])a[0], (double)a[1]),
            "gauss_from_recurrence" => Orthopoly.GaussFromRecurrence((double[])a[0], (double[])a[1]),
            "stieltjes" => Orthopoly.Stieltjes((double[])a[0], (double[])a[1], (int)(ulong)a[2]),
            "lanczos" => Orthopoly.Lanczos((double[])a[0], (double[])a[1], (int)(ulong)a[2]),
            _ => throw new InvalidOperationException(name),
        };
    }

    private static readonly HashSet<string> SpanFunctions = new() { "chebyshev_series", "legendre_series", "gauss_from_recurrence", "stieltjes", "lanczos" };

    private static object? ToParam(object a, Type t) =>
        t == typeof(nuint) ? (nuint)(ulong)a : t == typeof(int) ? checked((int)(ulong)a) : a;

    /// <summary>Makes the call of one transcript row and returns the text of the result (or the error kind).</summary>
    internal static string Call(string[] f)
    {
        bool single = f[1] == "f32";
        var args = Args(f[3], single);
        try
        {
            object? result;
            if (SpanFunctions.Contains(f[2]))
            {
                result = CallSpan(f[2], single, args);
            }
            else
            {
                MethodInfo? m = Names.Candidates(f[2], single).FirstOrDefault(c => c.GetParameters().Length == args.Count);
                if (m == null) { return "no method"; }
                object?[] values = args.Select((a, i) => ToParam(a, m.GetParameters()[i].ParameterType)).ToArray();
                result = m.Invoke(null, values);
            }
            return f[4] != "0" ? "no error" : Format(result);
        }
        catch (TargetInvocationException e) when (e.InnerException is OrthopolyException x)
        {
            return f[4] != "0" && x.Kind == OrthopolyException.KindOf(int.Parse(f[4], CultureInfo.InvariantCulture)) ? f[5] : "error " + x.Kind;
        }
        catch (OrthopolyException x)
        {
            return f[4] != "0" && x.Kind == OrthopolyException.KindOf(int.Parse(f[4], CultureInfo.InvariantCulture)) ? f[5] : "error " + x.Kind;
        }
        catch (OverflowException)
        {
            return "skipped";
        }
    }

    internal static string? Run(string path)
    {
        var bad = new List<string>();
        int done = 0;
        int skipped = 0;
        foreach (string line in File.ReadLines(path))
        {
            string[] f = line.Split('\t');
            if (f[0] != "CALL") { continue; }
            string got;
            try { got = Call(f); } catch (Exception e) { Console.WriteLine("EXC " + line + " " + e.Message); return "exception"; }
            if (got == "skipped") { skipped++; continue; }
            if (got != f[5]) { bad.Add(line + " -> " + got); }
            done++;
        }
        foreach (string b in bad.Take(8)) { Console.WriteLine("MISMATCH " + b); }
        Console.WriteLine($"replay: {done} calls, {skipped} skipped, {bad.Count} differ");
        return bad.Count > 0 || done == 0 ? $"{bad.Count} of {done} calls differ" : null;
    }
}

// Given 4 threads that call the library at the same time, each gets the same results as one thread.
internal static class Threads
{
    internal static string? Run(string path)
    {
        var rows = File.ReadLines(path).Select(l => l.Split('\t')).Where(f => f[0] == "CALL" && f[2] is "legendre_p" or "gauss_legendre" or "jacobi_p_all").Take(400).ToList();
        if (rows.Count == 0) { return "no rows"; }
        var results = new string?[4];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            int bad = 0;
            for (int round = 0; round < 5; round++)
            {
                foreach (string[] f in rows) { if (Replay.Call(f) != f[5]) { bad++; } }
                try { Orthopoly.LegendreP(1, double.NaN); bad++; } catch (OrthopolyException) { }
            }
            results[t] = bad == 0 ? null : bad + " differ";
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Console.WriteLine($"threads: 4 threads, {rows.Count} rows each");
        return results.FirstOrDefault(r => r != null);
    }
}

// Given the reference files of tests/fixtures, each associated Legendre and Zernike method matches them within the tolerance of the Rust tests.
internal static class SpecialFixtures
{
    private static double? P(string s) => s == "NA" ? null : double.Parse(s, CultureInfo.InvariantCulture);

    private static bool Near(double got, double? want, double rel, double abs) => want == null || Math.Abs(got - want.Value) <= rel * Math.Abs(want.Value) + abs;

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadLines(path).Where(l => l.Length > 0 && l[0] != '#' && !l.StartsWith("kind", StringComparison.Ordinal)).Select(l => l.Split('\t'));

    internal static string? Run(string headerPath)
    {
        string dir = Path.Combine(Path.GetDirectoryName(Path.GetFullPath(headerPath))!, "..", "..", "tests", "fixtures");
        int count = 0;
        foreach (string[] f in Rows(Path.Combine(dir, "assoc_legendre.tsv")))
        {
            nuint l = nuint.Parse(f[1], CultureInfo.InvariantCulture); nuint m = nuint.Parse(f[2], CultureInfo.InvariantCulture);
            double a = f[3] == "pi" ? Math.PI : double.Parse(f[3], CultureInfo.InvariantCulture);
            double?[] want = { P(f[4]), P(f[5]), P(f[6]) };
            double[] got;
            if (f[0] == "val")
            {
                got = new[] { Orthopoly.AssocLegendreP(l, m, a, Phase.CondonShortley), Orthopoly.AssocLegendrePOrthonormal(l, m, a, Phase.CondonShortley), Orthopoly.AssocLegendrePSchmidt(l, m, a, Phase.CondonShortley) };
            }
            else
            {
                got = new[] { Orthopoly.AssocLegendrePWithDtheta(l, m, a, Phase.CondonShortley).Slope, Orthopoly.AssocLegendrePOrthonormalWithDtheta(l, m, a, Phase.CondonShortley).Slope, Orthopoly.AssocLegendrePSchmidtWithDtheta(l, m, a, Phase.CondonShortley).Slope };
            }
            // The Rust test allows 50 times the tolerance near x = 1 at degree 200 or more (values) and at degree 200 or more (derivatives).
            double slack = l >= 200 && (f[0] == "dth" || Math.Abs(a) > 0.99) ? 50 : 1;
            for (int i = 0; i < 3; i++)
            {
                count++;
                if (!Near(got[i], want[i], 2e-11 * slack, 1e-14 * slack)) { return $"assoc_legendre {string.Join(' ', f)} column {i}: got {got[i]:R}"; }
            }
        }
        foreach (string[] f in Rows(Path.Combine(dir, "zernike.tsv")))
        {
            nuint n = nuint.Parse(f[1], CultureInfo.InvariantCulture); nint m = nint.Parse(f[2], CultureInfo.InvariantCulture);
            double x = double.Parse(f[3], CultureInfo.InvariantCulture); double y = double.Parse(f[4], CultureInfo.InvariantCulture);
            if (f[0] == "rad")
            {
                var d = Orthopoly.ZernikeRadialWithDerivative(n, m, x);
                count += 2;
                if (!Near(Orthopoly.ZernikeRadial(n, m, x), P(f[4]), 1e-10, 1e-12) || !Near(d.Value, P(f[4]), 1e-10, 1e-12) || !Near(d.Slope, P(f[5]), 1e-10, 1e-12)) { return "zernike radial " + string.Join(' ', f); }
            }
            else if (f[0] == "xy")
            {
                for (int k = 0; k < 2; k++)
                {
                    var norm = k == 0 ? ZernikeNorm.Unit : ZernikeNorm.Orthonormal;
                    var g = Orthopoly.ZernikeWithGradient(n, m, x, y, norm);
                    var w = new[] { P(f[5 + 3 * k]), P(f[6 + 3 * k]), P(f[7 + 3 * k]) };
                    count += 3;
                    if (!Near(g.Value, w[0], 1e-10, 1e-12) || !Near(g.Dx, w[1], 1e-10, 1e-12) || !Near(g.Dy, w[2], 1e-10, 1e-12)) { return "zernike gradient " + string.Join(' ', f); }
                    double r = Math.Sqrt((x * x) + (y * y));
                    if (r > 0 && r <= 1 && !Near(Orthopoly.Zernike(n, m, r, Math.Atan2(y, x), norm), w[0], 1e-9, 1e-11)) { return "zernike polar " + string.Join(' ', f); }
                }
            }
        }
        Console.WriteLine($"special fixtures: {count} values compared");
        return count == 0 ? "no rows" : Invalid();
    }

    // Given input that the library rejects, each new method throws an exception with the kind InvalidInput.
    private static string? Invalid()
    {
        var calls = new Action[]
        {
            () => Orthopoly.AssocLegendreP(2, 3, 0.5, Phase.CondonShortley),
            () => Orthopoly.AssocLegendreP(2, 1, 2.0, Phase.CondonShortley),
            () => Orthopoly.AssocLegendrePAll(2, double.NaN, Phase.Omitted),
            () => Orthopoly.RealSphericalHarmonic(2, 3, 0.5, 0.5, Phase.CondonShortley),
            () => Orthopoly.ZernikeRadial(3, 0, 0.5),
            () => Orthopoly.ZernikeRadial(2, 0, 1.5),
            () => Orthopoly.Zernike(2, 1, 0.5, 0.5, ZernikeNorm.Unit),
            () => Orthopoly.ZernikeOsaToNm(nuint.MaxValue),
        };
        for (int i = 0; i < calls.Length; i++)
        {
            try { calls[i](); return "no exception for invalid call " + i; }
            catch (OrthopolyException e) when (e.Kind == ErrorKind.InvalidInput || e.Kind == ErrorKind.OrderTooLarge) { }
        }
        try { Orthopoly.ZernikeRms(ReadOnlySpan<double>.Empty, ZernikeOrder.Osa, ZernikeNorm.Unit); return "no exception for empty coefficients"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.EmptySlice) { }
        return null;
    }
}

// Given plain calls with double and float arguments, they compile without a cast and keep their types and bits.
internal static class PlainOverloads
{
    internal static string? Run()
    {
        double d = Orthopoly.LegendreP(3, 0.5);
        float f = Orthopoly.LegendreP(3, 0.5f);
        Derivative dd = Orthopoly.JacobiPWithDerivative(2, 0.5, 0.25, 0.3);
        DerivativeF32 df = Orthopoly.JacobiPWithDerivative(2, 0.5f, 0.25f, 0.3f);
        if (BitConverter.DoubleToUInt64Bits(d) != BitConverter.DoubleToUInt64Bits(-0.4375)) { return "plain double value changed"; }
        if (BitConverter.SingleToUInt32Bits(f) != BitConverter.SingleToUInt32Bits(-0.4375f)) { return "plain float value changed"; }
        return dd.Value == Orthopoly.JacobiP(2, 0.5, 0.25, 0.3) && df.Value == Orthopoly.JacobiP(2, 0.5f, 0.25f, 0.3f) ? null : "derivative value differs";
    }
}

// Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it.
internal static class MeasuredReference
{
    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Max(Math.Abs(b), 1.0);

    internal static string? Run(string path)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(path).Where(l => l.Length > 0 && l[0] != '#'))
        {
            string[] f = line.Split('\t');
            nuint n = nuint.Parse(f[2], CultureInfo.InvariantCulture);
            double[] x = f[3].Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
            double[] want = f[4].Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
            if (f[0].StartsWith("recurrence_", StringComparison.Ordinal))
            {
                string[] parts = f[0].Split('_');
                Family fam = parts[1] switch { "laguerre" => Family.Laguerre, "gegenbauer" => Family.Gegenbauer, "jacobi" => Family.Jacobi, _ => throw new InvalidOperationException(f[0]) };
                double pb = x.Length > 1 ? x[1] : 0.0;
                MeasuredRecurrence rr = Orthopoly.RecurrenceCoefficients(fam, new Measured(x[0], 0.01), new Measured(pb, 0.0), n);
                MeasuredResult which = parts[2] == "alpha" ? rr.Alpha : rr.Beta;
                if (f[1] == "value")
                {
                    if (!Close(which.Value, want[0])) { return $"{line}: value {which.Value}"; }
                }
                else
                {
                    for (int i = 0; i < want.Length; i++) { if (!Close(which.Gradient[i], want[i])) { return $"{line}: partial {i} is {which.Gradient[i]}"; } }
                }
                rows++;
                continue;
            }
            Measured[] m = x.Select(v => new Measured(v, 0.1)).ToArray();
            MeasuredDerivative r = f[0] switch
            {
                "legendre_p" => Orthopoly.LegendrePWithDerivative(n, m[0]),
                "chebyshev_t" => Orthopoly.ChebyshevTWithDerivative(n, m[0]),
                "chebyshev_u" => Orthopoly.ChebyshevUWithDerivative(n, m[0]),
                "hermite_h" => Orthopoly.HermiteHWithDerivative(n, m[0]),
                "hermite_he" => Orthopoly.HermiteHeWithDerivative(n, m[0]),
                "laguerre_l" => Orthopoly.LaguerreLWithDerivative(n, m[0]),
                "gen_laguerre_l" => Orthopoly.GenLaguerreLWithDerivative(n, m[0], m[1]),
                "gegenbauer_c" => Orthopoly.GegenbauerCWithDerivative(n, m[0], m[1]),
                "jacobi_p" => Orthopoly.JacobiPWithDerivative(n, m[0], m[1], m[2]),
                _ => throw new InvalidOperationException(f[0]),
            };
            MeasuredResult o = f[1] == "value" ? r.Value : r.Slope;
            if (!o.IsAvailable) { rows++; continue; }
            if (o.Gradient.Count != want.Length) { return line + ": gradient length"; }
            for (int i = 0; i < want.Length; i++) { if (!Close(o.Gradient[i], want[i])) { return $"{line}: partial {i} is {o.Gradient[i]}"; } }
            double var = 0;
            for (int i = 0; i < want.Length; i++) { var += o.Gradient[i] * o.Gradient[i] * 0.01; }
            if (!Close(o.StdDev, Math.Sqrt(var)) && o.Warnings.Count == 0) { return $"{line}: std_dev {o.StdDev}"; }
            rows++;
        }
        Console.WriteLine($"measured reference: {rows} rows");
        return rows > 500 ? null : "too few rows: " + rows;
    }
}

// Given measured calls, the value has the plain bits, exact inputs give 0, bad std_dev throws, a near limit warns.
internal static class MeasuredRules
{
    internal static string Example()
    {
        var sb = new StringBuilder();
        sb.AppendLine(Orthopoly.LegendreP(3, 0.5).ToString(CultureInfo.InvariantCulture));
        sb.AppendLine(Orthopoly.LegendreP(3, new Measured(0.5, 0.01)).ToString());
        sb.AppendLine(Orthopoly.GenLaguerreL(3, new Measured(-0.95, 0.03), new Measured(0.5, 0.01)).ToString());
        return sb.ToString();
    }

    internal static string? Readme(string readme)
    {
        string text = File.ReadAllText(readme).Replace("\r\n", "\n", StringComparison.Ordinal);
        return text.Contains("```text\n" + Example() + "```", StringComparison.Ordinal) ? null : "the README example output differs from the run:\n" + Example();
    }

    internal static string? Run()
    {
        MeasuredResult a = Orthopoly.JacobiP(5, new Measured(0.5, 0.01), new Measured(0.25, 0.01), new Measured(0.3, 0.01));
        if (BitConverter.DoubleToUInt64Bits(a.Value) != BitConverter.DoubleToUInt64Bits(Orthopoly.JacobiP(5, 0.5, 0.25, 0.3))) { return "value bits differ"; }
        MeasuredResult z = Orthopoly.JacobiP(5, Measured.Exact(0.5), Measured.Exact(0.25), Measured.Exact(0.3));
        if (z.StdDev != 0.0 || z.Warnings.Count != 0) { return "exact inputs must give std_dev 0"; }
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try { Orthopoly.LegendreP(3, new Measured(0.5, bad)); return "no exception for std_dev " + bad; }
            catch (OrthopolyException e) when (e.Kind == ErrorKind.BadStdDev && e.Name == "std_dev") { }
        }
        MeasuredResult w = Orthopoly.GenLaguerreL(3, new Measured(-0.95, 0.03), new Measured(0.5, 0.01));
        if (w.Warnings.Count != 1 || !w.Warnings[0].Contains("near_limit", StringComparison.Ordinal) || !w.Warnings[0].Contains("alpha", StringComparison.Ordinal) || !w.ToString().Contains("warning", StringComparison.Ordinal)) { return "no near_limit warning that names x"; }
        try { Orthopoly.GenLaguerreL(3, new Measured(-1.5, 0.01), new Measured(0.5, 0.01)); return "no exception for a value outside the range"; }
        catch (OrthopolyException) { }
        double[] corr = { 1, 1, 1, 1 };
        MeasuredResult c = Orthopoly.GenLaguerreLPropagate(4, new[] { 0.5, 1.0 }, new[] { 0.1, 0.1 }, corr);
        MeasuredResult i = Orthopoly.GenLaguerreLPropagate(4, new[] { 0.5, 1.0 }, new[] { 0.1, 0.1 });
        if (c.Gradient.Count != 2 || i.Gradient.Count != 2) { return "gradient length"; }
        double g0 = c.Gradient[0], g1 = c.Gradient[1];
        if (Math.Abs(c.StdDev - Math.Abs(0.1 * (g0 + g1))) > 1e-12 * Math.Max(1, c.StdDev)) { return "full correlation std_dev"; }
        try { Orthopoly.LegendrePPropagate(3, new[] { 0.5, 0.5 }, new[] { 0.1 }); return "no length error"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.LengthMismatch) { }
        try { Orthopoly.RecurrenceCoefficients(Family.Jacobi, new Measured(-1.0, 0.01), new Measured(0.25, 0.01), 3); return "no exception for an invalid Jacobi parameter"; }
        catch (OrthopolyException e) when (e.Kind == ErrorKind.InvalidInput) { }
        MeasuredRecurrence rc = Orthopoly.RecurrenceCoefficients(Family.Jacobi, new Measured(0.5, 0.01), new Measured(0.25, 0.01), 3);
        RecurrencePair rp = Orthopoly.RecurrenceCoefficients(Family.Jacobi, 0.5, 0.25, 3);
        return rc.Alpha.Value == rp.Alpha && rc.Beta.Value == rp.Beta ? null : "recurrence bits differ";
    }
}
