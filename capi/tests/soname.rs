//! The shared library on Linux has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

/// The shared library, built in the debug profile of the workspace target folder.
#[cfg(test)]
fn shared_library() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest.join("..").join("target"));
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--lib",
            "-p",
            "ricemath-czt-capi",
        ])
        .current_dir(manifest)
        .status()
        .expect("cargo runs");
    assert!(status.success(), "building the shared library failed");
    let path = target.join("debug").join("libricemath_czt_capi.so");
    assert!(path.exists(), "missing {}", path.display());
    path
}

/// The text of readelf -d for a file.
#[cfg(test)]
fn dynamic_section(file: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf runs");
    String::from_utf8(out.stdout).expect("readelf prints text")
}

/// The NEEDED entries of readelf -d output.
#[cfg(test)]
fn needed(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_soname() {
    let section = dynamic_section(&shared_library());
    let soname = section
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .expect("the library has a SONAME");
    assert!(
        soname.contains("Library soname: [libricemath_czt_capi.so]"),
        "unexpected SONAME line: {soname}"
    );
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    let library = shared_library();
    let dir = std::env::temp_dir().join(format!("czt-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n").expect("write source");
    let program = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&program)
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-lm")
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");
    let names = needed(&dynamic_section(&program));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        names.iter().any(|name| name == "libricemath_czt_capi.so"),
        "NEEDED is {names:?}"
    );
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
