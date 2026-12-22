//! Native results for the Node fixture replay. No fixture values are stored here.
use super::Call;

#[cfg(test)]
fn numbers(text: &str) -> Vec<f64> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}

#[cfg(test)]
fn request(function: &str, args: &[&str]) -> (Call, u32, usize) {
    let mut call = Call::default();
    let number = |i: usize| args[i].parse::<f64>().unwrap();
    let (mode, m) = match function {
        "czt" => {
            call.params = [number(0), number(1), 0.0, 0.0, 0.0, 0.0];
            call.input = numbers(args[3]);
            (1, args[2].parse().unwrap())
        }
        "czt_spiral" => {
            call.params = [number(0), number(1), number(2), number(3), 0.0, 0.0];
            call.input = numbers(args[5]);
            (2, args[4].parse().unwrap())
        }
        "zoom_fft" => {
            call.params = [number(0), number(1), number(2), number(4), 0.0, 0.0];
            call.input = numbers(args[5]).chunks_exact(2).map(|v| v[0]).collect();
            (3, args[3].parse().unwrap())
        }
        "band_frequencies" => {
            call.params = [number(0), number(1), number(3), 0.0, 0.0, 0.0];
            (4, args[2].parse().unwrap())
        }
        _ => panic!("unknown fixture function"),
    };
    (call, mode, m)
}

#[test]
fn native_fixture_bits() {
    let text = include_str!("../../tests/fixtures/values.tsv");
    let mut count = 0;
    for (index, line) in text.lines().skip(2).enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let args: Vec<_> = fields[1].split(';').collect();
        assert!(fields[2].is_empty());
        let (call, mode, m) = request(fields[0], &args);
        for precision in [32, 64] {
            for function in if mode == 1 { vec![0, 1] } else { vec![mode] } {
                let out = if precision == 32 {
                    call.execute::<f32>(function, m)
                } else {
                    call.execute::<f64>(function, m)
                }
                .unwrap();
                let bits = out
                    .iter()
                    .map(|v| format!("{:016x}", v.to_bits()))
                    .collect::<Vec<_>>()
                    .join(",");
                println!("REFERENCE\t{precision}\t{index}\t{function}\t{bits}");
                count += 1;
            }
        }
    }
    assert_eq!(count, 260);
}

#[test]
fn release_drops_input_output_and_error_buffers() {
    super::release();
    assert_eq!(super::push(1.0), 1);
    assert_eq!(super::push(0.0), 1);
    assert_eq!(super::run(0, 64, 3), 0);
    assert!(super::retained() > 0);
    super::release();
    assert_eq!(super::retained(), 0);
    assert_eq!(super::run(0, 64, 3), 1);
    assert!(super::retained() > 0);
    super::release();
    assert_eq!(super::retained(), 0);
}
