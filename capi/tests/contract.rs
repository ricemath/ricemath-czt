//! The contract of the exports: coverage, errors, details and threads.

use core::ptr::{null, null_mut};
use ricemath_czt::Complex;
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
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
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
    assert_eq!(found, 6);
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
