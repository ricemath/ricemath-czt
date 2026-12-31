//! Check the plain words through the gate step and the checker's negative cases.

use std::path::Path;
use std::process::Command;

#[test]
fn plain_words_gate_step_checks_pages_and_rejects_bad_texts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The published crate does not contain the website or its tools.
    if !root.join("tools/check_plain_words.py").is_file() {
        return;
    }
    let result = Command::new("bash")
        .args([
            "-eu",
            "-c",
            "step() { :; }; . ./tools/gate.d/96-plain-words.sh",
        ])
        .current_dir(root)
        .output()
        .expect("run the plain words gate step");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("check_plain_words: ok,"));
}
