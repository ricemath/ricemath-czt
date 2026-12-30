//! Runs the self-test of `tools/gate_scope.py`: the shorter review gate keeps the right steps.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/gate_scope.py");
    if !tool.is_file() {
        println!("SKIPPED: tools/gate_scope.py is not in this package");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.is_err() {
        println!("SKIPPED: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
