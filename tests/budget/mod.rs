//! The numeric rules used by the existing Rust fixture replays.

use ricemath_czt::Float;

/// Return a requested budget only if it is no wider than the fixture rule.
#[cfg(test)]
pub(crate) fn checked<T: Float>(
    function: &str,
    n: usize,
    m: usize,
    scale: f64,
    requested: f64,
) -> f64 {
    let count = |v| f64::from(u32::try_from(v).unwrap());
    let factor = match function {
        "czt_direct" => 8.0 * count(n + 1),
        "czt" | "czt_batch" | "frft" | "frft_inverse" | "dtft_band" => 16.0 * count(n + 1),
        "czt_spiral" => 16.0 * count(n * (m + 1)),
        "zoom_fft" => 32.0 * count(n + 1),
        "band_frequencies" => 4.0,
        other => panic!("no fixture rule for {other}"),
    };
    let fixture = factor * T::EPSILON.to_f64() * scale;
    assert!(
        requested.is_finite() && requested >= 0.0 && requested <= fixture,
        "{function}: budget {requested:e} exceeds fixture rule {fixture:e}, n={n}, m={m}"
    );
    requested
}

/// Apply the fixture rule with an explicitly checked factor.
#[cfg(test)]
pub(crate) fn limit<T: Float>(function: &str, n: usize, m: usize, scale: f64) -> f64 {
    let count = |v| f64::from(u32::try_from(v).unwrap());
    let factor = match function {
        "czt_direct" => 8.0 * count(n + 1),
        "czt" | "czt_batch" | "frft" | "frft_inverse" | "dtft_band" => 16.0 * count(n + 1),
        "czt_spiral" => 16.0 * count(n * (m + 1)),
        "zoom_fft" => 32.0 * count(n + 1),
        "band_frequencies" => 4.0,
        other => panic!("no fixture rule for {other}"),
    };
    checked::<T>(function, n, m, scale, factor * T::EPSILON.to_f64() * scale)
}
