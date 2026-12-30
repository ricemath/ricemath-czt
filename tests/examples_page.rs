//! Tests of the check of the examples page (`tools/check_examples.py`).

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Run the check with the given program output on stdin; return its success.
fn check(output: &str) -> bool {
    let mut child = Command::new("python3")
        .current_dir(root())
        .args(["-I", "tools/check_examples.py"])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("python3 runs");
    child
        .stdin
        .take()
        .expect("stdin is open")
        .write_all(output.as_bytes())
        .expect("stdin is writable");
    child.wait().expect("check ends").success()
}

fn page_output() -> String {
    let page = std::fs::read_to_string(root().join("docs/pages/examples.md")).expect("page");
    let mut lines = Vec::new();
    let mut inside = false;
    for line in page.lines() {
        if line == "```text" {
            inside = true;
        } else if line == "```" {
            inside = false;
        } else if inside {
            lines.push(line);
        }
    }
    lines.join("\n")
}

#[test]
fn page_has_three_examples_and_the_check_accepts_its_output() {
    let page = std::fs::read_to_string(root().join("docs/pages/examples.md")).expect("page");
    assert!(page.matches("```rust").count() >= 3);
    assert!(check(&page_output()));
}

#[test]
fn check_fails_for_a_changed_output_and_for_an_empty_one() {
    assert!(!check(&page_output().replace("50.0 Hz", "51.0 Hz")));
    assert!(!check(""));
}
