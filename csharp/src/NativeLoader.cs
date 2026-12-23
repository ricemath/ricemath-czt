using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Czt;

internal static partial class Native
{
    internal const string Variable = "RICEMATH_CZT_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName()
    {
        if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows))
        {
            return "ricemath_czt_capi.dll";
        }

        if (RuntimeInformation.IsOSPlatform(OSPlatform.OSX))
        {
            return "libricemath_czt_capi.dylib";
        }

        return "libricemath_czt_capi.so";
    }

    private static string RuntimeId()
    {
        string os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win"
            : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx" : "linux";
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? fromVariable = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(fromVariable))
        {
            if (NativeLibrary.TryLoad(fromVariable, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"The file named by {Variable} ('{fromVariable}') does not load. The expected file name is {FileName()}.");
        }

        string file = FileName();
        string[] folders =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeId(), "native"),
            AppContext.BaseDirectory,
        };
        foreach (string folder in folders)
        {
            string candidate = Path.Combine(folder, file);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException($"The C library was not found. Set the environment variable {Variable} to the path of {file}, or put {file} in the system library path.");
    }
}
