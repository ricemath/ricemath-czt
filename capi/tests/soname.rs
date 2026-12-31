//! The shared library on Linux has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

/// The shared library built by the workspace test command.
#[cfg(test)]
fn shared_library() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || manifest.join("..").join("target"),
        |path| {
            let path = PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                manifest.join("..").join(path)
            }
        },
    );
    let library = "libricemath_czt_capi.so";
    let target_triple = env!("CZT_BUILD_TARGET");
    let candidates = [
        target.join(target_triple).join("debug").join(library),
        target.join("debug").join(library),
        target.join(target_triple).join("release").join(library),
        target.join("release").join(library),
    ];
    candidates.into_iter().find(|path| path.exists())
}

/// Whether this test runs on a target that may lack a shared library.
#[cfg(test)]
fn may_skip_missing_library() -> bool {
    cfg!(target_env = "musl") || env!("CZT_BUILD_HOST") != env!("CZT_BUILD_TARGET")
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
    let Some(library) = shared_library() else {
        if may_skip_missing_library() {
            eprintln!("shared C library is not available for this target; skipping SONAME check");
            return;
        }
        panic!("shared C library is missing on the build machine");
    };
    let section = dynamic_section(&library);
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
    let Some(library) = shared_library() else {
        if may_skip_missing_library() {
            eprintln!("shared C library is not available for this target; skipping link check");
            return;
        }
        panic!("shared C library is missing on the build machine");
    };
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
