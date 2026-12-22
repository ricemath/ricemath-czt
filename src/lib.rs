//! Chirp z-transform for f32 and f64: the spectrum on any arc or spiral of the z-plane, and a zoom into one frequency band with as many points as you want. `no_std`, no allocation, bit-identical on every platform through libm.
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
mod spiral;
mod uncertain;
mod zoom;

pub use band::{czt_batch, dtft_band, dtft_band_real, frft, frft_inverse};
pub use complex::Complex;
pub use direct::czt_direct;
pub use error::Error;
pub use fast::czt;
pub use fast::czt_scratch_len;
pub use float::Float;
pub use spiral::czt_spiral;
pub use uncertain::{
    Uncertainty, amplitude_phase_std, czt_u, czt_u_scratch_len, dtft_band_real_u, dtft_band_u,
    frft_u, zoom_fft_u,
};
pub use zoom::{band_frequencies, zoom_fft};
