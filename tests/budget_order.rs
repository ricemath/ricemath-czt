//! Budget order is checked against each function's fixture replay rule.

#[test]
fn fresh_replay_has_no_unproved_padding() {
    let text = include_str!("sverif.rs");
    let replay = text.split("fn replay<T: Float>").nth(1).unwrap().split("#[test]").next().unwrap();
    assert!(!replay.contains("n + 2"), "fresh replay budget exceeds its fixture rule");
    assert!(replay.contains("fixture_close::<T>"), "fresh replay must use its function's fixture rule");
}

#[test]
fn property_budgets_have_no_fixed_decimal_tolerances() {
    let text = include_str!("properties.rs");
    for (i, line) in text.lines().enumerate() {
        assert!(!line.contains("1e-"), "properties.rs:{}: property budget lacks fixture ordering", i + 1);
    }
}
