//! Given the platform workflow, when read, then each job tests the unpacked crate package.

use std::fs;
use std::path::Path;

#[cfg(test)]
fn workflow(file: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(".github/workflows").join(file)).unwrap()
}

/// The text of one job: from its header line to the next job header.
#[cfg(test)]
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap();
    let rest = &text[start + head.len()..];
    let end = rest
        .lines()
        .position(|l| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        .map_or(rest.len(), |n| {
            rest.lines().take(n).map(|l| l.len() + 1).sum()
        });
    rest[..end].to_string()
}

#[test]
fn given_release_ci_when_read_then_it_calls_the_platform_workflow() {
    assert!(workflow("release-ci.yml").contains("uses: ./.github/workflows/platform-tests.yml"));
}

#[test]
fn given_each_job_when_read_then_it_tests_the_unpacked_package() {
    let text = workflow("platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn given_native_and_alpine_when_read_then_exactly_one_crate_file_is_checked() {
    let text = workflow("platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn given_platform_jobs_when_read_then_c_library_build_precedes_soname_tests() {
    let text = workflow("platform-tests.yml");
    for name in ["native", "musl"] {
        let body = job(&text, name);
        let build = body.find("cargo build --release --locked -j 2 -p").unwrap();
        let test_position = body.find("--test soname").unwrap();
        assert!(
            build < test_position,
            "{name} builds C library before soname test"
        );
    }
    let emulated = job(&text, "emulated");
    let build = emulated
        .find("cross build --release --locked -j 2 --target")
        .unwrap();
    let test_position = emulated
        .find("cross test --release --locked -j 2 --target")
        .unwrap();
    assert!(
        build < test_position,
        "emulated builds C library before soname test"
    );
}

#[test]
fn given_the_windows_path_when_read_then_it_goes_through_cygpath() {
    assert!(job(&workflow("platform-tests.yml"), "native").contains("cygpath -u"));
}

#[test]
fn given_cross_config_when_read_then_qemu_targets_use_the_native_runner() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let text = fs::read_to_string(root.join(".github/cross.toml")).unwrap();
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = text.find(&format!("[target.{target}]")).unwrap();
        assert!(
            text[at..]
                .lines()
                .nth(1)
                .unwrap()
                .contains("runner = \"native\""),
            "{target}"
        );
    }
}
