//! Coverage: every f64 function of the C header has a function in `excel/` and in `excel-xll/`.
//! A missing name is reported by name. The exceptions each have a reason.

use std::fs;
use std::path::Path;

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

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

fn missing_in(names: &[String], language: &str, has: &dyn Fn(&str) -> bool) -> Vec<String> {
    let coverage = read(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "docs/language-coverage.md",
    );
    names
        .iter()
        .filter(|n| {
            !["ratio", "i64"].iter().any(|suffix| {
                n.ends_with(&format!("_{suffix}"))
                    && coverage.contains(&format!("| {language} | `*_{suffix}` |"))
            })
        })
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| !candidates(n).iter().any(|c| has(c)))
        .cloned()
        .collect()
}

#[test]
fn every_exception_has_a_reason() {
    for (name, reason) in EXCEPTIONS {
        assert!(!reason.trim().is_empty(), "exception {name} has no reason");
    }
}

#[test]
fn excel_has_every_header_function() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = read(root, "capi/include/ricemath_czt.h");
    let register = read(root, "excel/src/register.ts");
    let names = header_names(&header);
    assert!(!names.is_empty(), "the header names functions");
    let has = |id: &str| register.contains(&format!("{id}: fn."));
    let missing = missing_in(&names, "excel", &has);
    assert!(
        missing.is_empty(),
        "excel/ has no function for: {missing:?}"
    );
}

#[test]
fn xll_has_every_header_function() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = read(root, "capi/include/ricemath_czt.h");
    let udf = read(root, "excel-xll/src/udf_list.h");
    let names = header_names(&header);
    assert!(!names.is_empty(), "the header names functions");
    let has = |id: &str| udf.contains(&format!("\"CZT.{id}\""));
    let missing = missing_in(&names, "excel-xll", &has);
    assert!(
        missing.is_empty(),
        "excel-xll/ has no function for: {missing:?}"
    );
}
