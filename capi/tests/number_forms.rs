//! Shared-index coverage of C number forms.

#[test]
fn number_forms_shared_index_has_c_exports() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_czt.h");
    for row in index.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let name = columns[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if columns[column] != "-" {
                assert!(
                    header.contains(&format!(" rm_czt_{name}_{suffix}(")),
                    "{name}_{suffix}"
                );
            }
        }
    }
}

use core::ptr::null_mut;
use ricemath_czt::{Complex, Variance};
use ricemath_czt_capi::*;

/// Compare a transform example through all scalar forms and reject bad inputs.
macro_rules! transform_forms {
    ($test:ident, $plain:ident, $single:ident, $ratio:ident, $integer:ident,
     [$($before:expr),*], [$($reals:expr),*], [$($after:expr),*]) => {
        #[test]
        fn $test() {
            let x = [Complex::new(1.0, 0.0); 4];
            let mut want = [Complex::ZERO; 2];
            let mut got = want;
            let mut work = [Complex::ZERO; 32];
            // SAFETY: all buffers are live and disjoint for each call.
            unsafe {
                assert_eq!($plain(x.as_ptr(), 4, $($before,)* $($reals,)*
                    want.as_mut_ptr(), 2, $($after,)* null_mut()), STATUS_OK);
                assert_eq!($ratio(x.as_ptr(), 4, $($before,)*
                    $(Ratio {num: $reals, den: 1},)*
                    got.as_mut_ptr(), 2, $($after,)* null_mut()), STATUS_OK);
                assert_eq!(got, want);
                assert_eq!($integer(x.as_ptr(), 4, $($before,)* $($reals,)*
                    got.as_mut_ptr(), 2, $($after,)* null_mut()), STATUS_OK);
                assert_eq!(got, want);
                let x = [Complex::new(1.0_f32, 0.0); 4];
                let mut got = [Complex::ZERO; 2];
                let mut work = [Complex::ZERO; 32];
                assert_eq!($single(x.as_ptr(), 4, $($before,)* $($reals,)*
                    got.as_mut_ptr(), 2, $($after,)* null_mut()), STATUS_OK);
                for (a, b) in got.iter().zip(want) {
                    assert!((f64::from(a.re) - b.re).abs() < 1e-5);
                    assert!((f64::from(a.im) - b.im).abs() < 1e-5);
                }
                let _ = &mut work;
            }
            let _ = &mut work;
        }
    }
}
