//! Coverage check: `tools/check_language_functions.py` compares each language folder with the C header.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(root_dir: &Path, extra: &[&str]) -> (i32, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_language_functions.py"))
        .arg("--root")
        .arg(root_dir)
        .args(extra)
        .output()
        .expect("python3 runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A small tree: a header with `rm_czt_czt`, a Go file that has it, and an exception table.
fn small_tree(name: &str, table: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("czt_lang_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("capi/include")).expect("mkdir");
    fs::create_dir_all(dir.join("go")).expect("mkdir");
    fs::create_dir_all(dir.join("docs")).expect("mkdir");
    fs::write(dir.join("capi/include/x.h"), "int32_t rm_czt_czt(\n);\n").expect("write");
    fs::write(dir.join("go/a.go"), "func Czt() {}\n").expect("write");
    fs::write(dir.join("docs/language-coverage.md"), table).expect("write");
    dir
}

#[test]
fn real_tree_passes_and_prints_one_line_per_language() {
    let (code, out) = run(&root(), &[]);
    assert_eq!(code, 0, "{out}");
    let lines = out.lines().filter(|l| l.contains(" functions")).count();
    assert_eq!(lines, 13, "{out}");
}

#[test]
fn removed_function_is_named_by_the_self_test() {
    let (code, out) = run(&root(), &["--self-test"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("SELF-TEST OK"), "{out}");
}

#[test]
fn absent_function_is_named_with_its_language() {
    let dir = small_tree("absent", "| Language | Function | Reason |\n");
    fs::write(dir.join("go/a.go"), "func Other() {}\n").expect("write");
    let (code, out) = run(&dir, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("go: function czt is absent"), "{out}");
}

#[test]
fn reason_not_written_yet_fails() {
    let dir = small_tree(
        "reason",
        "| Language | Function | Reason |\n| --- | --- | --- |\n| ada | czt | not written yet |\n",
    );
    let (code, out) = run(&dir, &[]);
    assert_eq!(code, 1);
    assert!(
        out.contains("ada: exception for czt has no real reason"),
        "{out}"
    );
}

#[test]
fn exception_for_a_present_function_fails() {
    let dir = small_tree(
        "present",
        "| Language | Function | Reason |\n| --- | --- | --- |\n| go | czt | other name |\n",
    );
    let (code, out) = run(&dir, &[]);
    assert_eq!(code, 1);
    assert!(
        out.contains("go: exception for czt is not necessary"),
        "{out}"
    );
}
