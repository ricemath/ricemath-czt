//! The contract of the exports: coverage, errors, details and threads.

use core::ptr::{null, null_mut};
use ricemath_czt::{Complex, Variance};
use ricemath_czt_capi::*;

/// A detail record that is not yet written.
#[cfg(test)]
fn blank() -> Detail {
    Detail {
        kind: -1,
        name: [0; 32],
        reason: [0; 64],
    }
}

/// The text of a zero-ended array.
#[cfg(test)]
fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap();
    String::from_utf8(bytes[..end].to_vec()).unwrap()
}

#[test]
fn every_public_function_has_a_c_export() {
    let header = include_str!("../include/ricemath_czt.h");
    let mut found = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../src")).unwrap() {
        let path = entry.unwrap().path();
        // The folder src/generated/ holds the `_f32` and `_ratio` forms; the tool writes their documentation.
        if path.is_dir() {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        for line in source.lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found += 1;
            assert!(header.contains(&format!(" rm_czt_{name}(")), "{name}");
            if source.contains(&format!("pub fn {name}<T: Float>")) {
                assert!(header.contains(&format!(" rm_czt_{name}_f32(")), "{name}");
            }
        }
    }
    assert_eq!(found, 15);
}

#[test]
fn null_pointers_give_the_status_and_the_detail_and_write_nothing() {
    let x = [Complex::new(1.0, 0.0); 2];
    let mut out = [Complex::new(7.0, 7.0); 2];
    let scratch = [Complex::<f64>::ZERO; 8];
    let mut detail = blank();
    // SAFETY: the pointers are live, or null on purpose; the null is the case under test.
    let status =
        unsafe { rm_czt_czt_direct(null(), 2, 0.0, 0.5, out.as_mut_ptr(), 2, &raw mut detail) };
    assert_eq!(status, STATUS_NULL_POINTER);
    assert_eq!((detail.kind, text(&detail.name)), (4, "x".to_string()));
    assert_eq!(text(&detail.reason), "the pointer is null");
    // SAFETY: as above.
    let status = unsafe { rm_czt_czt_direct(x.as_ptr(), 2, 0.0, 0.5, null_mut(), 2, null_mut()) };
    assert_eq!(status, STATUS_NULL_POINTER);
    // SAFETY: as above.
    let status = unsafe {
        rm_czt_czt(
            x.as_ptr(),
            2,
            0.0,
            0.5,
            out.as_mut_ptr(),
            2,
            null_mut(),
            8,
            &raw mut detail,
        )
    };
    assert_eq!(
        (status, text(&detail.name)),
        (STATUS_NULL_POINTER, "scratch".to_string())
    );
    // SAFETY: as above.
    let status = unsafe { rm_czt_czt_scratch_len(2, 2, null_mut(), null_mut()) };
    assert_eq!(status, STATUS_NULL_POINTER);
    assert_eq!(out, [Complex::new(7.0, 7.0); 2]);
    assert_eq!(scratch, [Complex::<f64>::ZERO; 8]);
}

#[test]
fn inputs_that_rust_rejects_give_the_kind_and_keep_the_output() {
    let x = [Complex::new(1.0, 0.0); 2];
    let mut out = [Complex::new(7.0, 7.0); 3];
    let mut scratch = [Complex::new(5.0, 5.0); 2];
    let mut detail = blank();
    // SAFETY: the pointers and lengths come from live arrays.
    let status = unsafe {
        rm_czt_czt_direct(
            x.as_ptr(),
            2,
            3.0,
            0.5,
            out.as_mut_ptr(),
            3,
            &raw mut detail,
        )
    };
    assert_eq!(
        (status, detail.kind, text(&detail.name)),
        (STATUS_INVALID_INPUT, 1, "start".to_string())
    );
    // SAFETY: as above; the length 0 of `x` is the case under test.
    let status = unsafe {
        rm_czt_czt_direct(
            x.as_ptr(),
            0,
            0.0,
            0.5,
            out.as_mut_ptr(),
            3,
            &raw mut detail,
        )
    };
    assert_eq!(
        (status, text(&detail.name)),
        (STATUS_LENGTH, "x".to_string())
    );
    // SAFETY: as above; the scratch is too short on purpose.
    let status = unsafe {
        rm_czt_czt_spiral_f32(
            [Complex::new(1.0_f32, 0.0); 2].as_ptr(),
            2,
            Complex::new(1.0, 0.0),
            Complex::new(0.5, 0.0),
            [Complex::new(7.0_f32, 7.0); 3].as_mut_ptr(),
            3,
            [Complex::new(1.0_f32, 0.0); 2].as_mut_ptr(),
            2,
            &raw mut detail,
        )
    };
    assert_eq!(
        (status, text(&detail.name)),
        (STATUS_LENGTH, "scratch".to_string())
    );
    // SAFETY: as above.
    let status = unsafe {
        rm_czt_czt_spiral(
            x.as_ptr(),
            2,
            Complex::new(0.0, 0.0),
            Complex::new(0.5, 0.0),
            out.as_mut_ptr(),
            3,
            scratch.as_mut_ptr(),
            2,
            &raw mut detail,
        )
    };
    assert_eq!(
        (status, text(&detail.name)),
        (STATUS_INVALID_INPUT, "a".to_string())
    );
    let mut size = 99;
    // SAFETY: the pointer is live.
    let status = unsafe { rm_czt_czt_scratch_len(usize::MAX, 2, &raw mut size, &raw mut detail) };
    assert_eq!((status, size, detail.kind), (STATUS_OVERFLOW, 99, 3));
    // SAFETY: as above.
    let status = unsafe { rm_czt_czt_scratch_len(0, 2, &raw mut size, null_mut()) };
    assert_eq!((status, size), (STATUS_LENGTH, 99));
    // SAFETY: as above.
    let status = unsafe { rm_czt_czt_scratch_len(5, 4, &raw mut size, null_mut()) };
    assert_eq!((status, size), (STATUS_OK, 16));
    assert_eq!(out, [Complex::new(7.0, 7.0); 3]);
    assert_eq!(scratch, [Complex::new(5.0, 5.0); 2]);
}

#[test]
fn the_status_message_gives_the_needed_size() {
    let mut buffer: [core::ffi::c_char; 8] = [1; 8];
    // SAFETY: the buffer is live for 8 bytes.
    let needed = unsafe { rm_czt_status_message(STATUS_LENGTH, buffer.as_mut_ptr(), 8) };
    assert_eq!(needed, "a length is wrong".len() + 1);
    assert_eq!(buffer[7], 0);
    // SAFETY: a null buffer with the size 0 is valid.
    let again = unsafe { rm_czt_status_message(STATUS_LENGTH, null_mut(), 0) };
    assert_eq!(again, needed);
}

/// One transform with the exports.
#[cfg(test)]
fn transform(seed: f64) -> Vec<Complex<f64>> {
    let x: Vec<Complex<f64>> = (0..40)
        .map(|i| Complex::new(seed + f64::from(i), 1.0 / (1.0 + f64::from(i))))
        .collect();
    let mut out = vec![Complex::ZERO; 33];
    let mut scratch = vec![Complex::ZERO; 256];
    // SAFETY: the pointers and lengths come from live vectors that do not overlap.
    let status = unsafe {
        rm_czt_czt(
            x.as_ptr(),
            x.len(),
            0.1,
            0.01,
            out.as_mut_ptr(),
            out.len(),
            scratch.as_mut_ptr(),
            scratch.len(),
            null_mut(),
        )
    };
    assert_eq!(status, STATUS_OK);
    out
}

#[test]
fn four_threads_get_the_results_of_one_thread() {
    let want: Vec<_> = (0..4).map(|t| transform(f64::from(t))).collect();
    let handles: Vec<_> = (0..4)
        .map(|t| {
            std::thread::spawn(move || (0..50).map(|_| transform(f64::from(t))).collect::<Vec<_>>())
        })
        .collect();
    for (handle, want) in handles.into_iter().zip(want) {
        for got in handle.join().unwrap() {
            assert_eq!(got, want);
        }
    }
}

/// The buffers of one call, each filled with a mark that no export writes on an error.
#[cfg(test)]
struct Buffers<T> {
    cx: Vec<Complex<T>>,
    cstd: Vec<Complex<T>>,
    rx: Vec<T>,
    rstd: Vec<T>,
    out: Vec<Complex<T>>,
    fout: Vec<T>,
    var: Vec<Variance<T>>,
    scratch: Vec<Complex<T>>,
    amplitude: Vec<T>,
    phase: Vec<T>,
}

#[cfg(test)]
impl<T: ricemath_czt::Float + From<f32>> Buffers<T> {
    /// The buffers with the mark 7 in each output cell.
    fn new() -> Self {
        let one = T::from(1.0);
        let mark = T::from(7.0);
        Self {
            cx: vec![Complex::new(one, one); 64],
            cstd: vec![Complex::new(one, one); 64],
            rx: vec![one; 64],
            rstd: vec![one; 64],
            out: vec![Complex::new(mark, mark); 64],
            fout: vec![mark; 64],
            var: vec![
                Variance {
                    re: mark,
                    im: mark,
                    cov: mark
                };
                64
            ],
            scratch: vec![Complex::new(mark, mark); 512],
            amplitude: vec![mark; 4],
            phase: vec![mark; 4],
        }
    }

    /// Check that every output cell keeps its mark.
    fn assert_untouched(&self) {
        let mark = T::from(7.0);
        assert!(self.out.iter().all(|c| c.re == mark && c.im == mark));
        assert!(self.scratch.iter().all(|c| c.re == mark && c.im == mark));
        assert!(self.fout.iter().all(|v| *v == mark));
        assert!(
            self.var
                .iter()
                .all(|v| v.re == mark && v.im == mark && v.cov == mark)
        );
        assert!(self.amplitude.iter().all(|v| *v == mark));
        assert!(self.phase.iter().all(|v| *v == mark));
    }
}

/// The pointer, or null when it is the pointer under test.
#[cfg(test)]
fn c<T>(k: usize, i: usize, p: *const T) -> *const T {
    if k == i { null() } else { p }
}

/// The mutable pointer, or null when it is the pointer under test.
#[cfg(test)]
fn m<T>(k: usize, i: usize, p: *mut T) -> *mut T {
    if k == i { null_mut() } else { p }
}

/// Call with each of `count` pointers null in turn; each call must give the null status.
#[cfg(test)]
fn sweep(count: usize, call: impl Fn(usize) -> i32, name: &str) {
    for k in 0..count {
        assert_eq!(call(k), STATUS_NULL_POINTER, "{name}, pointer {k}");
    }
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_1() {
    sweep(
        2,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_direct(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_direct",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_2() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_spiral(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    Complex::new(1.0, 0.0),
                    Complex::new(1.0, 0.0),
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_spiral",
    );
    sweep(
        1,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_band_frequencies(0.0, 0.5, 1, m(k, 0, b.fout.as_mut_ptr()), 4, null_mut())
            };
            b.assert_untouched();
            s
        },
        "rm_czt_band_frequencies",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_3() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_zoom_fft(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    0.0,
                    0.5,
                    1.0,
                    1,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_zoom_fft",
    );
    sweep(
        2,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_direct_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_direct_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_4() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_f32",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_spiral_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    Complex::new(1.0, 0.0),
                    Complex::new(1.0, 0.0),
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_spiral_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_5() {
    sweep(
        1,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_band_frequencies_f32(
                    0.0,
                    0.5,
                    1,
                    m(k, 0, b.fout.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_band_frequencies_f32",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_zoom_fft_f32(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    0.0,
                    0.5,
                    1.0,
                    1,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_zoom_fft_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_6() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.5,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.5,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_7() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft_inverse(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft_inverse",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft_inverse_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft_inverse_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_8() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_9() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_real(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_real",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_real_f32(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_real_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_10() {
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_batch(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_batch",
    );
    sweep(
        3,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_batch_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    4,
                    0.0,
                    0.25,
                    m(k, 1, b.out.as_mut_ptr()),
                    4,
                    m(k, 2, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_batch_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_11() {
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_u(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_u",
    );
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_czt_u_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_czt_u_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_12() {
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft_u(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.5,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft_u",
    );
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_frft_u_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.5,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_frft_u_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_13() {
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_u(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_u",
    );
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_u_f32(
                    c(k, 0, b.cx.as_ptr()),
                    4,
                    c(k, 1, b.cstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_u_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_14() {
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_real_u(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    c(k, 1, b.rstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_real_u",
    );
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_dtft_band_real_u_f32(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    c(k, 1, b.rstd.as_ptr()),
                    4,
                    0.0,
                    0.25,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_dtft_band_real_u_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_15() {
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_zoom_fft_u(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    c(k, 1, b.rstd.as_ptr()),
                    4,
                    0.0,
                    0.5,
                    1.0,
                    1,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_zoom_fft_u",
    );
    sweep(
        5,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_zoom_fft_u_f32(
                    c(k, 0, b.rx.as_ptr()),
                    4,
                    c(k, 1, b.rstd.as_ptr()),
                    4,
                    0.0,
                    0.5,
                    1.0,
                    1,
                    m(k, 2, b.out.as_mut_ptr()),
                    4,
                    m(k, 3, b.var.as_mut_ptr()),
                    4,
                    m(k, 4, b.scratch.as_mut_ptr()),
                    4,
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_zoom_fft_u_f32",
    );
}

#[test]
fn every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing_16() {
    sweep(
        2,
        |k| {
            let mut b = Buffers::<f64>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_amplitude_phase_u(
                    Complex::new(1.0, 0.0),
                    Variance {
                        re: 1.0,
                        im: 1.0,
                        cov: 0.0,
                    },
                    m(k, 0, b.amplitude.as_mut_ptr()),
                    m(k, 1, b.phase.as_mut_ptr()),
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_amplitude_phase_u",
    );
    sweep(
        2,
        |k| {
            let mut b = Buffers::<f32>::new();
            // SAFETY: the pointers are live or null on purpose.
            let s = unsafe {
                rm_czt_amplitude_phase_u_f32(
                    Complex::new(1.0, 0.0),
                    Variance {
                        re: 1.0,
                        im: 1.0,
                        cov: 0.0,
                    },
                    m(k, 0, b.amplitude.as_mut_ptr()),
                    m(k, 1, b.phase.as_mut_ptr()),
                    null_mut(),
                )
            };
            b.assert_untouched();
            s
        },
        "rm_czt_amplitude_phase_u_f32",
    );
}
