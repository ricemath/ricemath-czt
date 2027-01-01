//! Static acceptance checks for the native Blood package. Behaviour tests live beside each module.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("package file is readable")
}

#[test]
fn workspace_and_package_declarations() {
    let workspace = read("blood/workspace.blood");
    assert!(workspace.contains("members: [\"czt\", \"check\"]"));
    assert!(workspace.contains("toolchain: \"0.0.25\""));
    let package = read("blood/czt/package.blood");
    for part in ["name: \"ricemath_czt\"", "version: \"0.1.0\"", "caps: []"] {
        assert!(package.contains(part), "{part}");
    }
    let check = read("blood/check/package.blood");
    for part in [
        "entry: \"check.main\"",
        "Dep { name: \"ricemath_czt\" }",
        "caps: [.Env, .Fs, .Stdio]",
    ] {
        assert!(check.contains(part), "{part}");
    }
    assert!(!check.contains("ffi"));
    let ignore = read(".gitignore");
    for part in ["blood/.blood/", "blood/*/.blood/"] {
        assert!(ignore.lines().any(|line| line == part));
    }
}

#[test]
fn native_sources_and_adjacent_tests() {
    for module in ["error", "complex", "spiral"] {
        let source = read(&format!("blood/czt/{module}.blood"));
        assert!(source.starts_with("namespace ricemath_czt\n"));
        for line in source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
        {
            for forbidden in [
                "extern",
                "ffi",
                "std.sys.",
                "std.num.exp",
                "std.num.sin",
                "std.num.cos",
                "std.num.pow",
                "std.num.hypot",
            ] {
                assert!(!line.contains(forbidden), "{module}: {line}");
            }
        }
        let tests = read(&format!("blood/czt/{module}_tests.blood"));
        assert!(tests.contains("test \""));
        for forbidden in ["@skip", "@target", "@tag(\"slow\")"] {
            assert!(!tests.contains(forbidden));
        }
    }
}

#[test]
fn compiler_fault_record() {
    let text = read("blood/COMPILER-BUGS.md");
    assert!(text.starts_with("# Blood compiler fault records\n"));
    assert!(!text.contains("<!-- user-page -->"));
    for part in [
        "reproducer",
        "package.blood",
        "commands",
        "blood --version",
        "OS version",
        "architecture",
        "Expected",
        "Actual",
        "Workaround",
        "Investigation",
    ] {
        assert!(text.contains(part), "{part}");
    }
}

#[test]
fn repository_acceptance_tests_stay_out_of_crate_package() {
    // These checks need Blood sources and .gitignore, which the Rust crate does not ship.
    let manifest = read("Cargo.toml");
    assert!(manifest.contains("\"!/tests/blood_package.rs\""));
}
