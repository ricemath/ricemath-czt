//! Checks the user-page registry text through the repository page checker.

use std::path::PathBuf;
use std::process::Command;

#[cfg(test)]
fn run_checker(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .args(args)
        .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")))
        .output()
        .expect("python3 is available in the gate")
}

#[test]
fn user_pages_reject_registry_absence_claims() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_pages.py").is_file() {
        eprintln!("SKIPPED: tools/check_pages.py is not in this package");
        return;
    }
    let self_test = run_checker(&["--self-test"]);
    assert!(
        self_test.status.success(),
        "page checker self-test failed: {}",
        String::from_utf8_lossy(&self_test.stderr)
    );
    let pages = run_checker(&[]);
    assert!(
        pages.status.success(),
        "page checker failed: {}",
        String::from_utf8_lossy(&pages.stderr)
    );
}
