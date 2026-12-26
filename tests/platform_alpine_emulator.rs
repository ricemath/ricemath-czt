//! Given the platform workflow, check that the Alpine script finds one .crate file and that the emulator is set up before the emulated tests.
#![cfg(test)]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";

fn workflow_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    fs::read_to_string(&path).expect("read platform-tests.yml")
}

// The Alpine lines from "set +f" to the check that exits 1 when the file is not a file.
fn alpine_find_script(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with("pkg_root="))
        .expect("the Alpine script sets pkg_root");
    assert_eq!(
        lines[start - 1].trim(),
        "set +f",
        "globbing must be on before the find line"
    );
    let end = lines
        .iter()
        .position(|line| line.contains("is not a file"))
        .expect("the Alpine script checks the .crate file");
    let mut script = String::from("set -eu\n");
    for line in &lines[start - 1..=end] {
        script.push_str(line.trim_start());
        script.push('\n');
    }
    script
}

fn scratch_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    let dir = env::temp_dir().join(format!("czt-alpine-find-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch folder");
    dir
}

// Runs the find part with sh in a folder that holds the given files under target/package.
fn run_find(script: &str, files: &[&str]) -> i32 {
    let dir = scratch_dir();
    let package = dir.join("target").join("package");
    fs::create_dir_all(&package).expect("create target/package");
    for file in files {
        fs::write(package.join(file), b"crate").expect("write a .crate file");
    }
    let script_path = dir.join("find.sh");
    fs::write(&script_path, script).expect("write the script");
    let status = Command::new("sh")
        .arg(&script_path)
        .current_dir(&dir)
        .env("CRATE_NAME", "demo")
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("run sh");
    fs::remove_dir_all(&dir).expect("remove scratch folder");
    status.code().unwrap_or(-1)
}

#[test]
fn given_one_none_or_two_crate_files_when_alpine_finds_package_then_exit_0_1_1() {
    let script = alpine_find_script(&workflow_text());
    assert_eq!(run_find(&script, &["demo-0.1.0.crate"]), 0, "one file");
    assert_eq!(run_find(&script, &[]), 1, "no file");
    assert_eq!(
        run_find(&script, &["demo-0.1.0.crate", "demo-0.2.0.crate"]),
        1,
        "two files"
    );
}

#[test]
fn given_emulated_job_when_read_then_binfmt_install_and_version_check_come_before_tests() {
    let text = workflow_text();
    let job = text
        .split("\n  emulated:")
        .nth(1)
        .expect("the workflow has an emulated job");
    let install = job
        .find("--install all")
        .expect("the emulated job installs the emulators");
    let version = job
        .find("binfmt --version")
        .expect("the emulated job reads the binfmt version");
    let tests = job
        .find("cross test --release")
        .expect("the emulated job runs cross test");
    assert!(install < version, "install comes before the version check");
    assert!(version < tests, "the version check comes before the tests");
    assert!(
        job.contains("-lt 8"),
        "the version check requires major 8 or later"
    );
}
