using System.Runtime.InteropServices;

namespace RiceMath.Czt;

/// <summary>A complex number of doubles.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex64(double Re, double Im);

/// <summary>A complex number of floats.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex32(float Re, float Im);

/// <summary>The variance of a complex output, in doubles.</summary>
/// <param name="Re">The variance of the real part.</param>
/// <param name="Im">The variance of the imaginary part.</param>
/// <param name="Cov">The covariance of the two parts.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Variance64(double Re, double Im, double Cov);

/// <summary>The variance of a complex output, in floats.</summary>
/// <param name="Re">The variance of the real part.</param>
/// <param name="Im">The variance of the imaginary part.</param>
/// <param name="Cov">The covariance of the two parts.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Variance32(float Re, float Im, float Cov);

/// <summary>Outputs with the variance of each output, in doubles.</summary>
/// <param name="Values">The outputs.</param>
/// <param name="Variances">The variance of each output.</param>
public readonly record struct Uncertain64(Complex64[] Values, Variance64[] Variances);

/// <summary>Outputs with the variance of each output, in floats.</summary>
/// <param name="Values">The outputs.</param>
/// <param name="Variances">The variance of each output.</param>
public readonly record struct Uncertain32(Complex32[] Values, Variance32[] Variances);

/// <summary>The uncertainty of an amplitude and of a phase, in doubles.</summary>
/// <param name="Amplitude">The uncertainty of the amplitude.</param>
/// <param name="Phase">The uncertainty of the phase, in radians.</param>
public readonly record struct AmplitudePhase64(double Amplitude, double Phase);

/// <summary>The uncertainty of an amplitude and of a phase, in floats.</summary>
/// <param name="Amplitude">The uncertainty of the amplitude.</param>
/// <param name="Phase">The uncertainty of the phase, in radians.</param>
public readonly record struct AmplitudePhase32(float Amplitude, float Phase);
