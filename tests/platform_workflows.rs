//! Given platform configuration, check the shared calls and checkout rules.
use std::{fs, path::Path, process::Command};

#[cfg(test)]
const SHARED_REVISION: &str = "cf8d8115f098bbce09c3b430c688cb653932723a";

#[cfg(test)]
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn given_workflows_when_read_then_shared_calls_use_package_names() {
    for (file, shared, inputs) in [
        (
            "release-ci.yml",
            "platform-tests.yml",
            vec![
                "crate-name: ricemath-czt",
                "c-library-package: ricemath-czt-capi",
                "wasm-package: ricemath-czt-wasm",
            ],
        ),
        (
            "wheels.yml",
            "platform-wheels.yml",
            vec![
                "python-package: pyrmathczt",
                "c-library-package: ricemath-czt-capi",
                "library-stem: ricemath_czt_capi",
                "package-kind: ctypes",
                "c-library-dir: capi",
                "replay-package: ricemath-czt",
                "replay-results-variable: CZT_REPLAY_RESULTS",
            ],
        ),
    ] {
        let text = fs::read_to_string(root().join(".github/workflows").join(file)).unwrap();
        assert!(text.contains(&format!(
            "uses: ricemath/ricemath-beams/.github/workflows/{shared}@{SHARED_REVISION}"
        )));
        for input in inputs {
            assert!(text.lines().any(|line| line.trim() == input), "{input}");
        }
        assert!(text.contains("tags: ['v*']"));
        assert!(text.contains("workflow_dispatch:"));
        assert!(!text.contains("push: { branches:"));
        assert!(!text.contains("publish"));
        assert!(!text.contains("macos-13"));
        assert!(!text.contains("macos-14"));
        assert!(!text.contains("runs-on:"));
    }
}

#[test]
fn given_attributes_when_read_then_text_is_lf_and_wasm_is_binary() {
    let text = fs::read_to_string(root().join(".gitattributes")).unwrap();
    assert!(text.lines().any(|line| line == "* text=auto eol=lf"));
    assert!(text.lines().any(|line| line == "*.wasm binary"));
}

#[test]
fn given_git_when_attributes_resolve_then_text_is_lf_and_wasm_is_binary() {
    let result = Command::new("git")
        .current_dir(root())
        .args([
            "-c",
            "core.autocrlf=true",
            "check-attr",
            "text",
            "eol",
            "--",
            "README.md",
            "wasm/js/ricemath_czt.wasm",
        ])
        .output();
    let output = match result {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("SKIPPED: git is not installed; cannot check checkout attributes");
            return;
        }
        Err(error) => panic!("cannot run git: {error}"),
    };
    assert!(output.status.success(), "{:?}", output.stderr);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("README.md: text: auto"));
    assert!(text.contains("README.md: eol: lf"));
    assert!(text.contains("wasm/js/ricemath_czt.wasm: text: unset"));
}
