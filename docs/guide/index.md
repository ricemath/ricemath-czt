<!-- user-page -->
# Guides

- [Find a spectrum](find-a-spectrum.md): choose equally spaced frequencies for complex samples.
- [Zoom into a band](zoom-into-a-band.md): inspect a real signal in hertz.
- [Label frequency points](label-frequency-points.md): build the frequency axis for a band.
- [Recover a signal](recover-a-signal.md): invert an ordinary discrete Fourier transform.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): how to give each sample a standard deviation and read the uncertainty of each output.

## Which function do I need?

| Question or other name | Guide and function |
|---|---|
| What frequencies does my signal contain? Chirp z-transform, CZT | [Find a spectrum](find-a-spectrum.md): `czt_direct`, `czt` |
| How do I inspect a narrow band? Zoom FFT | [Zoom into a band](zoom-into-a-band.md): `zoom_fft` |
| What frequency belongs to each output? Frequency grid, plot axis | [Label frequency points](label-frequency-points.md): `band_frequencies` |
| How do I undo a DFT? Inverse Fourier transform | [Recover a signal](recover-a-signal.md): `frft`, `frft_inverse` |
| How do sample errors affect a spectrum? Standard deviation, variance | [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `czt_u`, `amplitude_phase_u` |

For complex samples on a band, see [`dtft_band`](../fourier-extensions.md).
For points away from the unit circle, see [`czt_spiral`](../pages/functions.md#czt_spiral).
