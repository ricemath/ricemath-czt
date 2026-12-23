//! Given the Python package files, check the `_lib` package data and the loader order.
use std::{fs, path::Path};

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn given_pyproject_when_read_then_lib_is_package_data_and_old_patterns_stay() {
    let text = read("python/pyproject.toml");
    for pattern in [
        "\"_lib/*\"",
        "\"py.typed\"",
        "\"*.so\"",
        "\"*.dylib\"",
        "\"*.dll\"",
    ] {
        assert!(text.contains(pattern), "{pattern}");
    }
}

#[test]
fn given_loader_when_read_then_lib_folder_comes_first() {
    let text = read("python/pyrmathczt/__init__.py");
    let first = text.find("here / \"_lib\" / name").unwrap();
    let second = text.find("here / name").unwrap();
    assert!(first < second);
}

#[test]
fn given_wheels_workflow_when_read_then_test_command_is_passed() {
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("test-command:"));
    assert!(text.contains("package-kind: ctypes"));
    assert!(text.contains("import pyrmathczt, runpy"));
    assert!(text.contains("runpy.run_path(\"python/tests/test_czt.py\", run_name=\"__main__\")"));
}
