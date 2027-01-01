/* origin: FreeBSD /usr/src/lib/msun/src/k_sinf.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
 * Optimized by Bruce D. Evans.
 */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunPro, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

/* |sin(x)/x - s(x)| < 2**-37.5 (~[-4.89e-12, 4.824e-12]). */
const S1: f64 = f64::from_bits(0xbfc5_5555_54cb_ac77); /* -0x15555554cbac77.0p-55 */
const S2: f64 = f64::from_bits(0x3f81_1110_896e_fbb2); /*  0x111110896efbb2.0p-59 */
const S3: f64 = f64::from_bits(0xbf2a_00f9_e2ca_e774); /* -0x1a00f9e2cae774.0p-65 */
const S4: f64 = f64::from_bits(0x3ec6_cd87_8c3b_46a7); /*  0x16cd878c3b46a7.0p-71 */

#[expect(
    clippy::cast_possible_truncation,
    reason = "Locked libm rounds the kernel result to f32 here"
)]
pub(super) fn k_sinf(x: f64) -> f32 {
    let z = x * x;
    let w = z * z;
    let r = S3 + z * S4;
    let s = z * x;
    ((x + s * (S1 + z * S2)) + s * w * r) as f32
}
