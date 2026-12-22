//! Chirp z-transform for f32 and f64: the spectrum on any arc or spiral of the z-plane, and a zoom into one frequency band with as many points as you want. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `czt_direct`, type `Complex`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod direct;
mod error;
mod float;

pub use complex::Complex;
pub use direct::czt_direct;
pub use error::Error;
pub use float::Float;
