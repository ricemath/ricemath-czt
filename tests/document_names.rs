//! Document name audit, including negative controls.

use std::process::Command;

#[test]
fn documents_use_existing_names_and_no_machine_references()
-> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_document_names.py").exists() && !root.join("PLAN.md").exists() {
        return Ok(());
    }
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/check_document_names.py", "--self-test"])
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
