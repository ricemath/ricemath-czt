//! Chirp z-transform for f32 and f64: the spectrum on any arc or spiral of the z-plane, and a zoom into one frequency band with as many points as you want. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The seed has `czt_direct`, type `Complex`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod band;
mod complex;
mod direct;
mod error;
mod fast;
mod fft;
mod float;
mod number;
mod spiral;
mod uncertainty;
mod zoom;

pub use complex::Complex;
pub use direct::{czt_direct, czt_direct_ratio};
pub use error::Error;
pub use fast::czt_scratch_len;
pub use fast::{czt, czt_batch, czt_batch_ratio, czt_ratio};
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use spiral::czt_spiral;
pub use zoom::{band_frequencies, zoom_fft, zoom_fft_ratio};

pub use band::{Sample, dtft_band, frft, frft_inverse, frft_ratio};
pub use uncertainty::{Variance, amplitude_phase_u, czt_u, dtft_band_u, frft_u, zoom_fft_u};
