//! The gate stops with `MISSING TOOL: name` when a tool is not on PATH.

use std::path::Path;
use std::process::Command;

fn run(path: &str, tools: &str) -> (bool, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_tools.sh").is_file() {
        return (true, String::new());
    }
    let script = format!(". tools/gate_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .current_dir(root)
        .output()
        .expect("bash runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn require_tools_names_every_missing_tool() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gate_tools.sh")
        .is_file()
    {
        return;
    }
    let (ok, err) = run("/usr/bin:/bin", "no-such-tool-a ls no-such-tool-b");
    assert!(!ok);
    assert!(err.contains("MISSING TOOL: no-such-tool-a"), "{err}");
    assert!(err.contains("MISSING TOOL: no-such-tool-b"), "{err}");
    assert!(!err.contains("MISSING TOOL: ls"), "{err}");
}

#[test]
fn require_tools_passes_when_all_present() {
    let (ok, err) = run("/usr/bin:/bin", "ls cat");
    assert!(ok, "{err}");
}

#[test]
fn gate_scripts_have_no_skipped_line_for_a_missing_tool() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = std::fs::read_to_string(root.join("tools/gate.sh")) else {
        return;
    };
    for line in text.lines().filter(|l| l.contains("SKIPPED")) {
        assert!(!line.contains("not installed"), "{line}");
    }
}
