//! Each documented function is in the validation report or in `NOT_IN_REPORT` with a reason.

/// Functions with no reference rows in `tests/fixtures/values.tsv`. Each has a reason.
const NOT_IN_REPORT: [(&str, &str); 12] = [
    (
        "czt_scratch_len",
        "helper: returns a length, no reference values",
    ),
    (
        "czt_batch",
        "checked by bit equality with czt, no reference rows",
    ),
    (
        "dtft_band",
        "checked against the DFT and by a property, no reference rows",
    ),
    (
        "frft",
        "checked against the DFT and by a property, no reference rows",
    ),
    (
        "frft_inverse",
        "checked as the inverse of frft, no reference rows",
    ),
    (
        "czt_u",
        "checked against direct variance sums, no reference rows",
    ),
    (
        "frft_u",
        "checked against direct variance sums, no reference rows",
    ),
    (
        "dtft_band_real",
        "checked by bit equality with dtft_band on real input, no reference rows",
    ),
    (
        "dtft_band_real_u",
        "checked by bit equality with dtft_band_u on real input, no reference rows",
    ),
    (
        "dtft_band_u",
        "checked against direct variance sums, no reference rows",
    ),
    (
        "zoom_fft_u",
        "checked against direct variance sums, no reference rows",
    ),
    (
        "amplitude_phase_u",
        "checked by a seeded Monte Carlo run, no reference rows",
    ),
];

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let report = include_str!("../docs/validation-report.json");
    let pages = include_str!("../docs/pages/functions.md");
    let documented: Vec<&str> = pages
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .collect();
    assert!(documented.len() >= 15, "few sections found");
    for name in documented {
        let in_report = report.contains(&format!("\"name\":\"{name}\""));
        let listed = NOT_IN_REPORT.iter().find(|(n, _)| *n == name);
        match (in_report, listed) {
            (false, None) => panic!("{name} is neither in the report nor in NOT_IN_REPORT"),
            (true, Some(_)) => panic!("{name} is in the report and in NOT_IN_REPORT"),
            (false, Some((_, why))) => assert!(!why.is_empty(), "{name}: no reason"),
            (true, None) => {}
        }
    }
}
