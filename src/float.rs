//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//! All elementary functions go through `libm`: the results have the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon.
    const EPSILON: Self;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// The nearest integer, a tie away from 0.
    #[must_use]
    fn round(self) -> Self;
    /// The sine and the cosine.
    #[must_use]
    fn sin_cos(self) -> (Self, Self);
}

macro_rules! impl_float {
    ($t:ty, $from:path, $to:path, $round:path, $sin_cos:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn sin_cos(self) -> (Self, Self) {
                $sin_cos(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the narrowing to f32 is the purpose of this function"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(f32, f32_from_f64, f64::from, libm::roundf, libm::sincosf);
impl_float!(f64, f64_from_f64, f64_from_f64, libm::round, libm::sincos);
