//! Given platform configuration, check the shared calls and checkout rules.
use std::{fs, path::Path, process::Command};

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
        assert!(text.contains(&format!("uses: ./.github/workflows/{shared}")));
        for input in inputs {
            assert!(text.lines().any(|line| line.trim() == input), "{input}");
        }
        assert!(text.contains("tags: ['v*']") || file == "wheels.yml");
        assert!(!text.contains("publish") || file == "wheels.yml");
        assert!(text.contains("workflow_dispatch:"));
        assert!(!text.contains("push: { branches:"));
        assert!(!text.contains("macos-13"));
        assert!(!text.contains("macos-14"));
        assert!(!text.contains("runs-on:") || file == "wheels.yml");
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

#[test]
fn given_maven_workflow_when_read_then_only_a_v_tag_publishes_and_actions_are_pinned() {
    let text = fs::read_to_string(root().join(".github/workflows/maven.yml")).unwrap();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("environment: maven-central"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert_eq!(text.matches("environment:").count(), 1);
    assert!(text.contains("is not set in the environment maven-central"));
    assert!(text.contains("repo1.maven.org/maven2/com/ricemath/ricemath-czt"));
    let mut uses = 0;
    for line in text.lines() {
        let Some((_, action)) = line.split_once("uses: ") else {
            continue;
        };
        uses += 1;
        assert!(!action.starts_with("ricemath/"), "{line}");
        let (_, id) = action.split_once('@').expect(line);
        let id = id.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
    }
    assert!(uses >= 5);
}

#[test]
fn given_pom_when_read_then_it_has_central_fields_and_the_cargo_version() {
    let pom = fs::read_to_string(root().join("java/pom.xml")).unwrap();
    let cargo = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let version = cargo
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap();
    for field in [
        "<groupId>com.ricemath</groupId>",
        "<artifactId>ricemath-czt</artifactId>",
        "<url>https://ricemath.com</url>",
        "<name>MIT License</name>",
        "<name>Apache License, Version 2.0</name>",
        "<developers>",
        "<scm>",
        "maven-source-plugin",
        "maven-javadoc-plugin",
    ] {
        assert!(pom.contains(field), "{field}");
    }
    assert!(pom.contains(&format!("<version>{version}</version>")));
    assert!(!pom.contains("<dependencies>"));
}

#[test]
fn given_release_files_when_read_then_version_is_0_1_0_and_root_may_publish() {
    let cargo = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("version = \"0.1.0\""));
    assert!(!cargo.contains("publish = false"));
    assert!(cargo.contains("include = [\"/src/**\""));
    let lock = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    assert!(!lock.contains("version = \"0.0.0\""));
    let shown = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(root())
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&shown.stdout);
    assert!(log.contains("## 0.1.0 - 2026-12-24"));
}

#[test]
fn given_wheels_workflow_when_read_then_py_tag_publishes_to_pypi() {
    let text = fs::read_to_string(root().join(".github/workflows/wheels.yml")).unwrap();
    assert!(text.contains("tags: ['py-v*']"));
    assert!(!text.contains("tags: ['v*']"));
    assert!(text.contains("name: publish"));
    assert!(text.contains("needs: platform-wheels"));
    assert!(text.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(text.contains("environment: pypi"));
    assert!(text.contains("id-token: write"));
    assert_eq!(text.matches("runs-on:").count(), 1);
}

#[test]
fn given_workflows_when_read_then_uses_lines_are_local_or_pinned_to_a_full_commit() {
    let mut count = 0;
    for entry in fs::read_dir(root().join(".github/workflows")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let Some((_, action)) = line.split_once("uses:") else {
                continue;
            };
            let action = action.trim();
            count += 1;
            assert!(!action.contains("ricemath"), "{path:?}: {line}");
            if action.starts_with("./") {
                continue;
            }
            let (_, id) = action.split_once('@').expect(line);
            let id = id.split_whitespace().next().unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{path:?}: {line}"
            );
        }
    }
    assert!(count >= 10);
}
