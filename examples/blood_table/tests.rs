//! Acceptance checks for the disposable comparison table.
use super::*;

#[test]
fn rust_table_encoding() {
    // Given both precisions, when Rust computes the table, then every numeric
    // field uses fixed-width bits or decimal counts, with comma-separated lists.
    let mut output = Vec::new();
    table(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    for line in text.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[0];
        if name == "czt_scratch_len" {
            assert_eq!(fields.len(), 4);
            continue;
        }
        if name == "Error" {
            assert_eq!(fields.len(), 3);
            continue;
        }
        let single_result = matches!(name, "k_cosf" | "k_sinf");
        let last = fields.len() - 1;
        for (index, field) in fields.iter().enumerate().skip(1) {
            let integer = if name.starts_with("frft_u") {
                matches!(index, 4..=6)
            } else if name.starts_with("czt_u") || name.starts_with("dtft_band_u") {
                matches!(index, 5..=7)
            } else if name.starts_with("czt_direct") {
                index == 4
            } else if name.starts_with("zoom_fft") {
                matches!(index, 5..=7)
            } else if name.starts_with("band_frequencies") {
                matches!(index, 3..=4)
            } else if name.starts_with("frft_inverse") {
                matches!(index, 2..=3)
            } else if name.starts_with("frft") {
                matches!(index, 3..=4)
            } else if name.starts_with("dtft_band") {
                matches!(index, 4..=5)
            } else {
                false
            };
            if integer {
                field.parse::<usize>().unwrap();
                continue;
            }
            if ((name == "czt" || name == "czt_f32") && (index == 4 || index == 5))
                || (name.starts_with("czt_batch") && (index == 2 || index == 5 || index == 6))
            {
                field.parse::<usize>().unwrap();
                continue;
            }
            if name.starts_with("czt_spiral") && (index == 4 || index == 5) {
                field.parse::<usize>().unwrap();
                continue;
            }
            if name == "k_sin" && index == 3 {
                field.parse::<u8>().unwrap();
                continue;
            }
            if name == "rem_pio2_large" && (index == 1 || index == 2) {
                field.parse::<i32>().unwrap();
                continue;
            }
            if index == last && field.contains(':') {
                continue;
            }
            let width = if name.ends_with("_f32")
                || name == "sincosf"
                || name == "roundf"
                || (name == "rem_pio2f" && index == 1)
                || (single_result && index == last)
            {
                8
            } else {
                16
            };
            for bits in field.split(',').filter(|value| !value.is_empty()) {
                assert_eq!(bits.len(), width, "{line}");
                u64::from_str_radix(bits, 16).unwrap();
            }
        }
    }
}

#[test]
fn complete_comparison_cases() {
    // Given fixture inputs and Rust edges, when the table is generated, then
    // every ported function and precision has its cases and errors with reasons.
    let mut output = Vec::new();
    table(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    for suffix in ["", "_f32"] {
        for name in [
            "Complex.new",
            "Complex.add",
            "Complex.sub",
            "Complex.mul",
            "czt_spiral",
            "czt_u",
            "frft_u",
            "dtft_band_u",
            "dtft_band_u_real",
            "amplitude_phase_u",
        ] {
            let prefix = format!("{name}{suffix}\t");
            assert!(
                text.lines()
                    .filter(|line| line.starts_with(&prefix))
                    .count()
                    >= 3
            );
        }
        for error in [
            "Length:x:1:0",
            "Length:scratch:3:0",
            "Length:scratch:3:1",
            "Length:scratch:3:2",
            "InvalidInput:x:must be finite",
            "InvalidInput:a:must be finite and nonzero",
            "InvalidInput:w:must be finite and nonzero",
            "Overflow:czt_spiral",
        ] {
            assert!(
                text.lines()
                    .any(|line| line.starts_with(&format!("czt_spiral{suffix}\t"))
                        && line.ends_with(error))
            );
        }
    }
    for (variant, reason) in [
        ("InvalidInput", "must be finite"),
        ("Length", "expected"),
        ("Overflow", "the value does not fit"),
        ("Write", "the writer reported an error"),
    ] {
        assert!(text.lines().any(|line| line.starts_with(&format!("Error\t{variant}")) && line.contains(reason)));
    }
    let fixtures = include_str!("../../tests/fixtures/values.tsv");
    let inputs: Vec<_> = fixtures
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            (fields.next()? == "czt_spiral").then(|| fields.next().unwrap())
        })
        .collect();
    assert_eq!(inputs.len(), SPIRAL_INPUTS.len());
    for (row, &(parts, ar, ai, wr, wi, m)) in inputs.iter().zip(SPIRAL_INPUTS) {
        let fields: Vec<_> = row.split(';').collect();
        let values: Vec<f64> = fields[5].split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(values, parts);
        assert_eq!(
            [ar, ai, wr, wi],
            core::array::from_fn(|i| fields[i].parse::<f64>().unwrap())
        );
        assert_eq!(m, fields[4].parse::<usize>().unwrap());
    }
}

#[test]
fn fresh_rust_results() {
    // Given two different inputs, when the row is generated, then the result
    // changes with the Rust calculation. Production source reads no input file.
    let one = Complex::new(1.0_f64, 0.0);
    let mut output = Vec::new();
    spiral(&mut output, &[one], one, one, 1, 1).unwrap();
    spiral(&mut output, &[one + one], one, one, 1, 1).unwrap();
    let text = String::from_utf8(output).unwrap();
    let rows: Vec<_> = text.lines().collect();
    assert!(rows[0].ends_with(&pair(one)));
    assert!(rows[1].ends_with(&pair(one + one)));
    let source = include_str!("../blood_table.rs");
    for forbidden in [
        "include_str!",
        "read_to_string",
        "File::",
        "std::fs",
        "Command::",
    ] {
        assert!(!source.contains(forbidden));
    }
}

#[test]
fn module_work_guardrails() {
    // Given the native modules, when their source is checked, then no foreign
    // linkage or forbidden standard math call is present in library code.
    for source in [
        include_str!("../../blood/czt/complex.blood"),
        include_str!("../../blood/czt/error.blood"),
        include_str!("../../blood/czt/spiral.blood"),
        include_str!("../../blood/czt/fast.blood"),
        include_str!("../../blood/czt/wide.blood"),
        include_str!("../../blood/czt/zoom.blood"),
        include_str!("../../blood/czt/band.blood"),
    ] {
        assert!(source.starts_with("namespace ricemath_czt\n"));
        for line in source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
        {
            for forbidden in ["extern", "ffi", "std.sys."] {
                assert!(!line.contains(forbidden), "{line}");
            }
            for name in [
                "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos",
                "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt",
                "hypot", "erf", "erfc",
            ] {
                assert!(!line.contains(&format!(".{name}(")), "{line}");
            }
        }
    }
}

#[test]
fn comparison_writer_errors_are_returned() {
    // Given a writer that fails, when the table writes a row, then the caller
    // gets the I/O error instead of a panic or a silently truncated table.
    struct Broken;
    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("test writer failure"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assert_eq!(table(&mut Broken).unwrap_err().kind(), io::ErrorKind::Other);
}

#[test]
fn all_ten_math_functions_have_fixed_sequence_coverage() {
    // Given the fixed inputs, when the table runs, then all ten math functions
    // have at least 2000 rows and both sine/cosine results retain their bits.
    let mut output = Vec::new();
    table(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    for name in [
        "k_cos",
        "k_cosf",
        "k_sin",
        "k_sinf",
        "rem_pio2_large",
        "rem_pio2",
        "rem_pio2f",
        "hypot",
        "sincos",
        "sincosf",
    ] {
        let rows: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with(&format!("{name}\t")))
            .collect();
        assert!(rows.len() >= 2000, "{name}: {} rows", rows.len());
        if name == "sincos" || name == "sincosf" || name == "roundf" {
            for row in rows {
                let f: Vec<_> = row.split('\t').collect();
                let got = f[2].split(',').collect::<Vec<_>>();
                assert_eq!(got.len(), 2);
                if name == "sincos" {
                    let x = f64::from_bits(u64::from_str_radix(f[1], 16).unwrap());
                    let (s, c) = libm::sincos(x);
                    assert_eq!(f[2], format!("{:016x},{:016x}", s.to_bits(), c.to_bits()));
                } else {
                    let x = f32::from_bits(u32::from_str_radix(f[1], 16).unwrap());
                    let (s, c) = libm::sincosf(x);
                    assert_eq!(f[2], format!("{:08x},{:08x}", s.to_bits(), c.to_bits()));
                }
            }
        }
    }
}

#[test]
fn fast_and_dependency_fixture_inputs_are_complete() {
    let fixtures = include_str!("../../tests/fixtures/values.tsv");
    let mut output = Vec::new();
    table(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    for suffix in ["", "_f32"] {
        for name in [
            "czt",
            "czt_batch",
            "zoom_fft",
            "band_frequencies",
            "frft",
            "frft_inverse",
            "dtft_band",
            "dtft_band_real",
        ] {
            assert!(
                text.lines()
                    .filter(|l| l.starts_with(&format!("{name}{suffix}\t")))
                    .count()
                    >= 3,
                "{name}{suffix}"
            );
        }
    }
    for line in fixtures.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != "czt" {
            continue;
        }
        let args: Vec<_> = f[1].split(';').collect();
        let start: f64 = args[0].parse().unwrap();
        let step: f64 = args[1].parse().unwrap();
        let m: usize = args[2].parse().unwrap();
        let values: Vec<f64> = args[3].split(',').map(|v| v.parse().unwrap()).collect();
        assert!(
            DIRECT_INPUTS
                .iter()
                .any(|&(p, a, b, len)| p == values && a == start && b == step && len == m)
        );
    }
    for path in ["fast", "zoom", "band"] {
        let source = std::fs::read_to_string(format!("blood/czt/{path}.blood")).unwrap();
        let checker = include_str!("../../blood/check/main.blood");
        for line in source.lines().filter(|l| l.starts_with("pub fn ")) {
            let name = line
                .strip_prefix("pub fn ")
                .unwrap()
                .split('(')
                .next()
                .unwrap();
            assert!(checker.contains(&format!("\"{name}\"")), "{name}");
        }
    }
}
