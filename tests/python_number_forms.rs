//! Run the Python number-form contract through the project test runner.

use std::process::Command;

#[test]
fn number_forms_and_existing_python_contracts() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("python/tests/test_number_forms.py")
        .is_file()
    {
        return; // The published Rust package does not contain the Python package.
    }
    for path in [
        "python/tests/test_number_forms.py",
        "python/tests/test_czt.py",
        "python/tests/test_assistant.py",
        "python/tests/test_wheel_contract.py",
    ] {
        let output = Command::new("python3")
            .args(["-I", path])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("Python runs");
        assert!(
            output.status.success(),
            "{path}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
