//! Shared-index coverage of C number forms.

#[test]
fn number_forms_shared_index_has_c_exports() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_czt.h");
    for row in index.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let name = columns[1];
        for (column, suffix) in [(3, "f32"), (4, "u"), (5, "ratio"), (6, "i64")] {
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

#[test]
fn number_forms_native_struct_and_array_examples() {
    let x = [Complex::new(1.0_f32, 0.0); 2];
    let mut got = [Complex::ZERO; 2];
    let mut want = got;
    let mut scratch = [Complex::ZERO; 8];
    ricemath_czt::frft_inverse(&x, &mut want, &mut scratch).unwrap();
    // SAFETY: all buffers are live and disjoint, with their exact lengths.
    unsafe {
        assert_eq!(
            rm_czt_frft_inverse_f32(
                x.as_ptr(),
                2,
                got.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                8,
                null_mut()
            ),
            STATUS_OK
        );
    }
    assert_eq!(got, want);
    let a = Complex::new(1.0, 0.0);
    ricemath_czt::czt_spiral(&x, a, a, &mut want, &mut scratch).unwrap();
    // SAFETY: all buffers are live and disjoint, with their exact lengths.
    unsafe {
        assert_eq!(
            rm_czt_czt_spiral_f32(
                x.as_ptr(),
                2,
                a,
                a,
                got.as_mut_ptr(),
                2,
                scratch.as_mut_ptr(),
                8,
                null_mut()
            ),
            STATUS_OK
        );
    }
    assert_eq!(got, want);
    let value = Complex::new(3.0_f32, 4.0);
    let variance = Variance {
        re: 1.0,
        im: 1.0,
        cov: 0.0,
    };
    let want = ricemath_czt::amplitude_phase_u(value, variance).unwrap();
    let (mut amplitude, mut phase) = (0.0, 0.0);
    // SAFETY: each output points to a separate live scalar.
    unsafe {
        assert_eq!(
            rm_czt_amplitude_phase_u_f32(
                value,
                variance,
                &raw mut amplitude,
                &raw mut phase,
                null_mut()
            ),
            STATUS_OK
        );
    }
    assert_eq!((amplitude, phase), want);
}

#[test]
fn number_forms_error_details_and_integer_boundaries() {
    let x = [Complex::new(1.0, 0.0); 2];
    let mut out = [Complex::new(7.0, 7.0); 2];
    let mut detail = Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 64],
    };
    for value in [
        Ratio { num: 1, den: 0 },
        Ratio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
    ] {
        // SAFETY: pointers refer to live, disjoint arrays and the detail record.
        unsafe {
            assert_eq!(
                rm_czt_czt_direct_ratio(
                    x.as_ptr(),
                    2,
                    value,
                    Ratio { num: 0, den: 1 },
                    out.as_mut_ptr(),
                    2,
                    &raw mut detail
                ),
                STATUS_INVALID_INPUT
            );
        }
        assert_eq!(detail.kind, STATUS_INVALID_INPUT);
        assert_eq!(&detail.name[..6], b"start\0");
        assert_eq!(out, [Complex::new(7.0, 7.0); 2]);
    }
    // Empty transforms still validate exact scalar conversions before buffer validation.
    for value in [i64::MIN, i64::MAX, i64::from(i32::MAX)] {
        let want = if value == i64::MAX {
            STATUS_INVALID_INPUT
        } else {
            STATUS_LENGTH
        };
        // SAFETY: zero lengths need no buffer pointers.
        unsafe {
            assert_eq!(
                rm_czt_czt_direct_i64(core::ptr::null(), 0, value, 0, null_mut(), 0, null_mut()),
                want
            );
        }
    }
}
