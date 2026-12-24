using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Orthopoly;

internal static class Loader
{
    internal const string Variable = "RICEMATH_ORTHOPOLY_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_orthopoly_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_orthopoly_capi.dylib"
        : "libricemath_orthopoly_capi.so";

    // The portable runtime id of the package folders runtimes/<rid>/native.
    internal static string Rid =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux") + "-" +
        RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();

    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library) { return 0; }
        string? chosen = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(chosen))
        {
            if (NativeLibrary.TryLoad(chosen, out nint h)) { return h; }
            throw Missing($"the file {chosen} named by {Variable} cannot be loaded");
        }
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint p)) { return p; }
        string beside = Path.Combine(AppContext.BaseDirectory, FileName);
        if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out nint b)) { return b; }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out nint s)) { return s; }
        throw Missing("no library was found in the package or on the system path");
    }

    internal static DllNotFoundException Missing(string why) =>
        new($"ricemath-orthopoly: {why}. Set the environment variable {Variable} to the full path of {FileName}.");
}
