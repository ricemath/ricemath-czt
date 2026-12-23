package com.ricemath.czt;

/**
 * The uncertainty of the amplitude and of the phase of a value, for floats.
 *
 * @param amplitude the standard uncertainty of the amplitude
 * @param phase the standard uncertainty of the phase, in radians
 */
public record AmplitudePhase32(float amplitude, float phase) {
}
