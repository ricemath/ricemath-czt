//! The complex number of the crate: two floats, real part first.

use core::ops::{Add, Mul, Sub};

use crate::Float;

/// A complex number. The layout is that of a C struct with the real part first.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// 0.
    pub const ZERO: Self = Self {
        re: T::ZERO,
        im: T::ZERO,
    };

    /// The number `re + i im`.
    ///
    /// Both components keep their bits, for f32 and f64. Their units are the caller's units.
    /// All values are accepted, including NaN and infinity. No arithmetic is done.
    ///
    /// # Errors
    /// This constructor cannot fail.
    ///
    /// # References
    ///
    /// Method: section `complexnew` of `docs/methods/complex.md`. Kind: definition.
    ///
    /// # Examples
    /// ```
    /// use ricemath_czt::Complex;
    /// const Z: Complex<f32> = Complex::new(1.0, -2.0);
    /// assert_eq!((Z.re, Z.im), (1.0, -2.0));
    /// ```
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.re + b.re, self.im + b.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.re - b.re, self.im - b.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(
            self.re * b.re - self.im * b.im,
            self.re * b.im + self.im * b.re,
        )
    }
}
