using System;
using System.Linq;
using RiceMath.Czt;

var x = Enumerable.Repeat(new Complex64(1, 0), 3).ToArray();
Complex64[] result = Spectrum.CztSpiral(x, new Complex64(1, 0), new Complex64(0.5, 0), 3);
foreach (Complex64 c in result)
{
    Console.WriteLine($"{c.Re} {c.Im}");
}
