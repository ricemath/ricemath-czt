using System;
using System.Text;

namespace RiceMath.Czt;

/// <summary>The transforms of the C library, in both precisions.</summary>
public static unsafe partial class Spectrum
{
    private const int DetailSize = 100;
    private const int NameOffset = 4;
    private const int NameSize = 32;
    private const int ReasonOffset = 36;
    private const int ReasonSize = 64;

    /// <summary>Give the size of the scratch slice of <c>Czt</c>.</summary>
    /// <param name="n">The number of input items.</param>
    /// <param name="m">The number of outputs.</param>
    /// <returns>The size in items, or <c>null</c> when it does not fit.</returns>
    public static nuint? CztScratchLen(nuint n, nuint m)
    {
        nuint size;
        byte* detail = stackalloc byte[DetailSize];
        int status = Native.rm_czt_czt_scratch_len(n, m, &size, detail);
        return status == 0 ? size : null;
    }

    private static int CheckCount(int m, string name)
    {
        if (m < 0)
        {
            throw new CztException(CztErrorKind.InvalidInput, name, "must not be negative");
        }

        return m;
    }

    private static int ScratchCount(int n, int m)
    {
        if (m == 0)
        {
            return n;
        }

        nuint? need = CztScratchLen((nuint)n, (nuint)m);
        long total = (long)n + m + (need.HasValue ? (long)need.Value : 0);
        if (total > int.MaxValue)
        {
            throw new CztException(CztErrorKind.Overflow, "m", "the result is too large");
        }

        return (int)total;
    }

    private static T[] Trim<T>(T[] array, int count) =>
        array.Length == count ? array : array.AsSpan(0, count).ToArray();

    private static string Text(byte* start, int offset, int size)
    {
        int length = 0;
        while (length < size && start[offset + length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start + offset, length);
    }

    private static void Check(int status, byte* detail)
    {
        if (status == 0)
        {
            return;
        }

        throw new CztException(
            CztException.KindOf(status),
            Text(detail, NameOffset, NameSize),
            Text(detail, ReasonOffset, ReasonSize));
    }
}
