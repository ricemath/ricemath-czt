//! A missing name is reported by name (a test of a function: it stays in the crate package).

/// Header function base names (`rm_czt_` removed) for `f64`. The `_f32` forms are not listed.
fn header_names(header: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in header.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("int32_t rm_czt_") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && !name.ends_with("_f32") && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// Upper-case candidate ids of a header name: the name, and the name without its `czt_` prefix.
fn candidates(name: &str) -> Vec<String> {
    let upper = name.to_ascii_uppercase();
    let mut out = vec![upper.clone()];
    if let Some(short) = upper.strip_prefix("CZT_") {
        out.push(short.to_string());
    }
    out
}

/// Names that a folder does not offer, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[(
    "czt_scratch_len",
    "sizing helper: the work size is set by the caller in C, a sheet has no buffer to size",
)];

fn missing_in(names: &[String], has: &dyn Fn(&str) -> bool) -> Vec<String> {
    names
        .iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| !candidates(n).iter().any(|c| has(c)))
        .cloned()
        .collect()
}

#[test]
fn a_missing_name_is_named() {
    let header = "int32_t rm_czt_dtft_band_real_u(\nint32_t rm_czt_no_such_function(\n";
    let names = header_names(header);
    let has = |_: &str| false;
    let missing = missing_in(&names, &has);
    assert_eq!(
        missing,
        vec![
            "dtft_band_real_u".to_string(),
            "no_such_function".to_string()
        ]
    );
}
