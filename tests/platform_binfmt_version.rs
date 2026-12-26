//! Given the platform workflow, check that the binfmt version step reads the version from both standard output and standard error.
#![cfg(test)]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";
const STEP_NAME: &str = "name: Check binfmt emulator version";

fn workflow_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    fs::read_to_string(&path).expect("read platform-tests.yml")
}

// The shell lines of the binfmt version step, with the 10 spaces of the run block removed.
fn version_step_script(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let name = lines
        .iter()
        .position(|line| line.contains(STEP_NAME))
        .expect("the workflow has the binfmt version step");
    let run = name
        + lines[name..]
            .iter()
            .position(|line| line.trim() == "run: |")
            .expect("the step has a run block");
    let mut script = String::from("set -eu\n");
    for line in &lines[run + 1..] {
        if line.trim().is_empty() {
            script.push('\n');
            continue;
        }
        if !line.starts_with("          ") {
            break;
        }
        script.push_str(&line["          ".len()..]);
        script.push('\n');
    }
    assert!(
        script.contains("tonistiigi/binfmt --version 2>&1"),
        "the step reads standard error too"
    );
    script
}

fn scratch_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    let dir = env::temp_dir().join(format!("czt-binfmt-version-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch folder");
    dir
}

// Writes a docker stand-in whose body is the given shell text, runs the step with it first on PATH, and returns the exit code.
fn run_step(script: &str, docker_body: &str) -> i32 {
    let dir = scratch_dir();
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).expect("create the stand-in folder");
    let docker = bin.join("docker");
    fs::write(&docker, format!("#!/bin/sh\n{docker_body}\n")).expect("write the docker stand-in");
    let status = Command::new("chmod")
        .arg("+x")
        .arg(&docker)
        .status()
        .expect("run chmod");
    assert!(status.success(), "chmod the stand-in");
    let script_path = dir.join("step.sh");
    fs::write(&script_path, script).expect("write the step script");
    let path = format!(
        "{}:{}",
        bin.display(),
        env::var("PATH").unwrap_or_default()
    );
    let status = Command::new("bash")
        .arg(&script_path)
        .current_dir(&dir)
        .env("PATH", path)
        .status()
        .expect("run bash");
    fs::remove_dir_all(&dir).expect("remove scratch folder");
    status.code().unwrap_or(-1)
}

#[test]
fn given_version_on_standard_error_when_step_runs_then_it_passes() {
    let script = version_step_script(&workflow_text());
    let code = run_step(&script, "echo 'binfmt version 8.1.2' >&2");
    assert_eq!(code, 0, "a version on standard error is read");
}

#[test]
fn given_no_version_text_when_step_runs_then_it_fails() {
    let script = version_step_script(&workflow_text());
    let code = run_step(&script, "true");
    assert_ne!(code, 0, "no version text must fail the step");
}

#[test]
fn given_version_below_8_when_step_runs_then_it_fails() {
    let script = version_step_script(&workflow_text());
    let code = run_step(&script, "echo 'binfmt version 7.0.0' >&2");
    assert_ne!(code, 0, "a version older than 8 must fail the step");
}
