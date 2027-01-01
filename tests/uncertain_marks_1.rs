//! Check the uncertainty reasons of the six forms in this task.
#![cfg(test)]

use std::{fs, path::Path};

#[test]
fn named_functions_have_no_open_uncertainty_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        eprintln!("docs/number-forms is absent in the unpacked package; marks check skipped");
        return;
    }
    let mut faults = Vec::new();
    for (module, name) in [
        ("band", "frft_inverse"),
        ("direct", "czt_direct"),
        ("fast", "czt_batch"),
        ("spiral", "czt_spiral"),
        ("uncertainty", "amplitude_phase_u"),
        ("zoom", "band_frequencies"),
    ] {
        let text = fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason_column = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|column| column == "reason")
            .unwrap();
        let reason = lines
            .find(|line| line.split('\t').next() == Some(name))
            .and_then(|line| line.split('\t').nth(reason_column));
        match reason {
            None => faults.push(format!("{module}::{name}: missing row or reason column")),
            Some(reason) if reason.contains("to do") => {
                faults.push(format!("{module}::{name}: {reason}"));
            }
            Some(_) => {}
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
