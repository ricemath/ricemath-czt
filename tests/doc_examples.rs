//! Run the complete Rust programs in the task guides.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
fn guide_root() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if root.join("docs/guide").is_dir() {
        Some(root)
    } else {
        eprintln!("task guides are absent from the crate package; skip repository checks");
        None
    }
}

#[cfg(test)]
fn libraries() -> Result<Vec<PathBuf>, Box<dyn core::error::Error>> {
    let executable = std::env::current_exe()?;
    // Cargo can use either a shared deps folder or separate build folders.
    let folder = executable
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "deps" || name == "build")
        })
        .ok_or("no Cargo dependency folder")?;
    let mut pending = vec![folder.to_path_buf()];
    let mut found = Vec::new();
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rlib") {
                found.push(path);
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
fn rust_examples_pass(page: &Path) -> Result<bool, Box<dyn core::error::Error>> {
    let libraries = libraries()?;
    let library = libraries
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("libricemath_czt-"))
        })
        .max_by_key(|path| path.metadata().and_then(|meta| meta.modified()).ok())
        .ok_or("no compiled library")?;
    let mut command = Command::new("rustdoc");
    command
        .args(["--test", "--edition=2024"])
        .arg(page)
        .arg("--extern")
        .arg(format!("ricemath_czt={}", library.display()));
    for path in &libraries {
        if let Some(parent) = path.parent() {
            command
                .arg("-L")
                .arg(format!("dependency={}", parent.display()));
        }
    }
    let output = command.output()?;
    Ok(output.status.success())
}

#[test]
fn index_links_four_complete_runnable_guides() -> Result<(), Box<dyn core::error::Error>> {
    let Some(root) = guide_root() else {
        return Ok(());
    };
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("numbers-with-an-uncertainty.md"));
    assert!(index.contains("Which function do I need?"));
    for name in [
        "find-a-spectrum",
        "zoom-into-a-band",
        "label-frequency-points",
        "recover-a-signal",
    ] {
        assert!(
            index.contains(&format!("({name}.md)")),
            "missing guide: {name}"
        );
        let path = root.join(format!("docs/guide/{name}.md"));
        let page = std::fs::read_to_string(&path)?;
        assert_eq!(page.matches("```rust\n").count(), 1);
        assert_eq!(page.matches("```python\n").count(), 1);
        assert!(rust_examples_pass(&path)?, "Rust example failed: {name}");
    }
    Ok(())
}

#[test]
fn wrong_guide_result_fails() -> Result<(), Box<dyn core::error::Error>> {
    let Some(root) = guide_root() else {
        return Ok(());
    };
    let page = std::fs::read_to_string(root.join("docs/guide/find-a-spectrum.md"))?;
    assert!(page.contains("2.000"));
    let changed = page.replace("2.000", "9.000");
    let path = root.join("target/wrong-guide-result.md");
    std::fs::write(&path, changed)?;
    assert!(!rust_examples_pass(&path)?);
    std::fs::remove_file(path)?;
    Ok(())
}
