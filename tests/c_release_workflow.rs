//! Given the C archive workflow, check pinned actions, runners, names and the publish rule.
use std::{fs, path::Path};

fn text(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn given_workflow_when_read_then_actions_have_full_commit_ids() {
    let wf = text(".github/workflows/c-release.yml");
    let mut count = 0;
    for line in wf.lines().filter(|l| l.trim_start().starts_with("- uses:")) {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let (_, rev) = spec
            .split('@')
            .collect::<Vec<_>>()
            .split_first()
            .map(|(a, b)| (*a, b[0]))
            .unwrap();
        let id = rev.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        count += 1;
    }
    assert!(count >= 4);
    assert!(!wf.contains("ricemath/"));
}

#[test]
fn given_workflow_when_read_then_no_retired_runner_and_all_platforms() {
    let wf = text(".github/workflows/c-release.yml");
    for bad in ["macos-13", "macos-14"] {
        assert!(!wf.contains(bad), "{bad}");
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(wf.contains(&format!("target: {t}")), "{t}");
    }
    assert!(wf.contains("SHA256SUMS"));
}

#[test]
fn given_workflow_when_read_then_only_tags_publish_and_names_match_cargo() {
    let wf = text(".github/workflows/c-release.yml");
    assert!(wf.contains("tags: ['v*', 'c-v*']"));
    assert!(wf.contains("workflow_dispatch:"));
    assert!(
        wf.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    let capi = text("capi/Cargo.toml");
    let root = text("Cargo.toml");
    assert!(root.contains("name = \"ricemath-czt\""));
    assert!(
        capi.contains("name = \"ricemath-czt-capi\"")
            && capi.contains("name = \"ricemath_czt_capi\"")
    );
    assert!(wf.contains("LIB_CAPI_PACKAGE: ricemath-czt-capi"));
    assert!(wf.contains("LIB_CAPI_FILE: ricemath_czt_capi"));
    assert!(wf.contains("LIB_HEADER: ricemath_czt.h"));
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("capi/include/ricemath_czt.h")
            .exists()
    );
}

#[test]
fn given_c_api_doc_when_read_then_it_has_download_steps_and_platforms() {
    let d = text("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("SHA256SUMS"));
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-pc-windows-msvc",
        "aarch64-apple-darwin",
    ] {
        assert!(d.contains(t), "{t}");
    }
}

#[test]
fn given_matrix_when_read_then_arm_windows_levels_and_names_are_there() {
    let wf = text(".github/workflows/c-release.yml");
    assert!(wf.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert_eq!(wf.matches("level: baseline").count(), 6);
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("target: {t}\n");
            assert!(wf.contains(&entry));
            assert!(wf.contains(&format!(
                "level: {l}\n            rustflags: \"-C target-cpu={l} -C target-feature=-fma\""
            )));
        }
    }
    assert_eq!(wf.matches("level: x86-64-v").count(), 4);
    assert!(!wf.contains("target-cpu=native"));
    assert!(wf.contains("package=\"${package}-${LEVEL}\""));
    assert!(wf.contains("-eq 10"));
    assert!(wf.contains("-arch=$arch") && wf.contains("'arm64' } else { 'x64'"));
}
