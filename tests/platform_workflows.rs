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
fn given_nuget_workflow_when_read_then_only_a_v_tag_publishes_and_actions_are_pinned() {
    let text = fs::read_to_string(root().join(".github/workflows/nuget.yml")).unwrap();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("environment: nuget"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert_eq!(text.matches("environment:").count(), 1);
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
    assert!(text.contains("is not set in the environment nuget"));
    assert!(text.contains("api.nuget.org/v3-flatcontainer/ricemath.czt"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
        "win-arm64",
    ] {
        assert!(text.contains(rid), "{rid}");
    }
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
fn given_csproj_when_read_then_it_has_package_fields_and_the_cargo_version() {
    let project = fs::read_to_string(root().join("csharp/src/RiceMath.Czt.csproj")).unwrap();
    let cargo = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let version = cargo
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap();
    for field in [
        format!("<Version>{version}</Version>"),
        "<PackageId>RiceMath.Czt</PackageId>".to_string(),
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>".to_string(),
        "<PackageReadmeFile>README.md</PackageReadmeFile>".to_string(),
        "<RepositoryUrl>https://github.com/ricemath/ricemath-czt</RepositoryUrl>".to_string(),
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>".to_string(),
    ] {
        assert!(project.contains(&field), "{field}");
    }
    assert!(!project.contains("<PackageReference"));
}
