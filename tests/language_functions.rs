//! Coverage check: `tools/check_language_functions.py` compares each language folder with the C header.

use std::path::PathBuf;
use std::process::Command;

fn run(extra: &[&str]) -> (i32, String) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(extra)
        .output()
        .expect("python3 runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn real_tree_passes() {
    let (code, text) = run(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.starts_with("languages: good,"), "{text}");
}

#[test]
fn self_test_passes() {
    let (code, text) = run(&["--self-test"]);
    assert_eq!(code, 0, "{text}");
}
