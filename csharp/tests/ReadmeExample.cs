using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

namespace RiceMath.Czt.Tests;

/// <summary>Checks that the first C# program of csharp/README.md is the program in csharp/examples, and that its output is right.</summary>
internal static class ReadmeExampleCheck
{
    public static void Check(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md")).Replace("\r\n", "\n");
        string code = Block(readme, "```csharp\n", "```");
        int outputAt = readme.IndexOf("Output:", StringComparison.Ordinal);
        Require(outputAt >= 0, "the page has no Output block");
        string output = Block(readme.Substring(outputAt), "```text\n", "```");

        string program = File.ReadAllText(Path.Combine(root, "csharp", "examples", "first_spiral.cs")).Replace("\r\n", "\n");
        string expected = File.ReadAllText(Path.Combine(root, "csharp", "examples", "first_spiral.out.txt")).Replace("\r\n", "\n");
        Require(code == program, "the program of the page differs from csharp/examples/first_spiral.cs");
        Require(output == expected, "the output of the page differs from csharp/examples/first_spiral.out.txt");

        // Run the program's calls with the values that the program states, then compare with its output.
        var lines = Run(code);
        Require(lines == output, "the output of the page is not what the program prints:\n" + lines);
    }

    private static string Block(string text, string open, string close)
    {
        int start = text.IndexOf(open, StringComparison.Ordinal);
        Require(start >= 0, "no block " + open.Trim());
        start += open.Length;
        int end = text.IndexOf("\n" + close, start, StringComparison.Ordinal);
        Require(end >= 0, "unclosed block " + open.Trim());
        return text.Substring(start, end + 1 - start);
    }

    private static string Run(string code)
    {
        var rep = Regex.Match(code, @"Repeat\(new Complex64\(([^,]+), ([^)]+)\), (\d+)\)");
        var spiral = Regex.Match(code, @"CztSpiral\(x, new Complex64\(([^,]+), ([^)]+)\), new Complex64\(([^,]+), ([^)]+)\), (\d+)\)");
        Require(rep.Success && spiral.Success, "the program has no Repeat or CztSpiral call of the form the check reads");
        var inv = CultureInfo.InvariantCulture;
        Complex64 One(Match m, int g) => new(double.Parse(m.Groups[g].Value, inv), double.Parse(m.Groups[g + 1].Value, inv));
        var x = Enumerable.Repeat(One(rep, 1), int.Parse(rep.Groups[3].Value, inv)).ToArray();
        var result = Spectrum.CztSpiral(x, One(spiral, 1), One(spiral, 3), int.Parse(spiral.Groups[5].Value, inv));
        return string.Concat(result.Select(c => c.Re.ToString(inv) + " " + c.Im.ToString(inv) + "\n"));
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }
}
