//! Budget order is checked against each function's fixture replay rule.

#[cfg(test)]
mod budget;

#[test]
fn fresh_replay_has_no_unproved_padding() {
    let text = include_str!("sverif.rs");
    let replay = text
        .split("fn replay<T: Float>")
        .nth(1)
        .unwrap()
        .split("#[test]")
        .next()
        .unwrap();
    assert!(
        !replay.contains("n + 2"),
        "fresh replay budget exceeds its fixture rule"
    );
    assert!(
        replay.contains("fixture_close::<T>"),
        "fresh replay must use its function's fixture rule"
    );
}

#[test]
fn transform_property_budgets_have_no_fixed_decimal_tolerances() {
    let text = include_str!("properties.rs");
    let transforms = text.split("fn uncertainty_is_the_square").next().unwrap();
    for (i, line) in transforms.lines().enumerate() {
        assert!(
            !line.contains("1e-"),
            "properties.rs:{}: property budget lacks fixture ordering",
            i + 1
        );
    }
}

/// Check both types, rectangular sizes and a small scale without a unit floor.
#[cfg(test)]
fn order<T: ricemath_czt::Float>() {
    for n in [1_usize, 3, 17, 4096, 65536] {
        for m in [1_usize, 5, 19] {
            for scale in [0.0, 0.03125, 1.0, 32.0] {
                for (function, factor) in [
                    ("czt_direct", 8 * (n + 1)),
                    ("czt", 16 * (n + 1)),
                    ("frft", 16 * (n + 1)),
                    ("frft_inverse", 16 * (n + 1)),
                    ("dtft_band", 16 * (n + 1)),
                    ("czt_spiral", 16 * n * (m + 1)),
                    ("zoom_fft", 32 * (n + 1)),
                    ("band_frequencies", 4),
                ] {
                    let fixture =
                        f64::from(u32::try_from(factor).unwrap()) * T::EPSILON.to_f64() * scale;
                    assert_eq!(
                        budget::limit::<T>(function, n, m, scale),
                        fixture,
                        "{function}"
                    );
                }
            }
        }
    }
}

#[test]
fn each_function_and_size_uses_its_fixture_rule() {
    order::<f64>();
    order::<f32>();
}

#[test]
fn widened_budget_copy_fails_and_names_the_function() {
    for function in [
        "czt_direct",
        "czt",
        "czt_spiral",
        "zoom_fft",
        "band_frequencies",
    ] {
        let original = budget::limit::<f64>(function, 7, 5, 0.03125);
        let copy = f64::from_bits(original.to_bits() + 1);
        let failure =
            std::panic::catch_unwind(|| budget::checked::<f64>(function, 7, 5, 0.03125, copy));
        let message = failure.expect_err("wider copied budget was accepted");
        let message = message.downcast_ref::<String>().unwrap();
        assert!(
            message.contains(function) && message.contains("exceeds fixture rule"),
            "{message}"
        );
    }
}
