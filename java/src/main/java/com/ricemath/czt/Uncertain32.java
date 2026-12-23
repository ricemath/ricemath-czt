package com.ricemath.czt;

/**
 * A complex result with the variance of each output, for floats.
 *
 * @param values the outputs as pairs: real part, imaginary part
 * @param variance the variances as triples: real part, imaginary part, covariance
 */
public record Uncertain32(float[] values, float[] variance) {
}
