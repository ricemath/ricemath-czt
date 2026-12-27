//! Tests of the install section of `python/README.md`.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The page, or `None` in the unpacked package, which does not hold `python/README.md`.
fn page() -> Option<String> {
    std::fs::read_to_string(root().join("python/README.md")).ok()
}

/// The install section: the text from `## Install` up to `## Example`.
#[cfg(test)]
fn install_section(text: &str) -> &str {
    let start = text.find("## Install").expect("install heading");
    let end = text.find("## Example").expect("example heading");
    &text[start..end]
}

/// Lines of the install section that are inside a code block.
#[cfg(test)]
fn code_lines(section: &str) -> Vec<&str> {
    let mut inside = false;
    let mut lines = Vec::new();
    for line in section.lines() {
        if line.starts_with("```") {
            inside = !inside;
        } else if inside {
            lines.push(line);
        }
    }
    lines
}

/// Faults of a page: a missing `PyPI` install line, or a line that says the package is not published.
#[cfg(test)]
fn faults(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let section = install_section(text);
    let lines = code_lines(section);
    let pypi = lines.iter().position(|l| *l == "pip install pyrmathczt");
    match pypi {
        None => found.push("no pip install pyrmathczt line".to_string()),
        Some(at) => {
            let source = lines.iter().position(|l| l.starts_with("cargo build"));
            if source.is_some_and(|s| s < at) {
                found.push("source build comes before the PyPI install".to_string());
            }
        }
    }
    let lower = text.to_lowercase();
    if lower.contains("not published") || lower.contains("nothing is published") {
        found.push("page says the package is not published".to_string());
    }
    found
}

#[test]
fn page_starts_install_with_pip_install_pyrmathczt() {
    let Some(text) = page() else {
        return;
    };
    assert!(faults(&text).is_empty(), "faults: {:?}", faults(&text));
    let lines = code_lines(install_section(&text));
    assert_eq!(lines.first().copied(), Some("pip install pyrmathczt"));
}

#[test]
fn page_does_not_say_the_package_is_not_published() {
    let Some(text) = page() else {
        return;
    };
    let lower = text.to_lowercase();
    assert!(!lower.contains("not published"));
    assert!(!lower.contains("nothing is published"));
    assert!(text.contains("The release on PyPI can have fewer functions than this page."));
}

#[test]
fn source_build_steps_are_in_order_and_come_from_the_repository_root() {
    let Some(text) = page() else {
        return;
    };
    let lines = code_lines(install_section(&text));
    assert_eq!(
        lines,
        vec![
            "pip install pyrmathczt",
            "cargo build --offline --locked --release --manifest-path capi/Cargo.toml",
            "cp target/release/libricemath_czt_capi.so python/pyrmathczt/",
            "pip install ./python",
        ]
    );
    // Each source file that a step copies is tracked in git or made by the step before it.
    assert!(root().join("python/pyrmathczt/__init__.py").is_file());
    assert!(root().join("capi/Cargo.toml").is_file());
}

#[test]
fn a_page_without_the_install_line_fails() {
    let Some(text) = page() else {
        return;
    };
    let broken = text.replace("pip install pyrmathczt\n", "");
    let found = faults(&broken);
    assert!(
        found
            .iter()
            .any(|f| f.contains("no pip install pyrmathczt line"))
    );
}

#[test]
fn a_page_that_says_not_published_fails() {
    let Some(text) = page() else {
        return;
    };
    let broken = text.replace(
        "The release on PyPI can have fewer functions than this page.",
        "Nothing is published in this release.",
    );
    let found = faults(&broken);
    assert!(found.iter().any(|f| f.contains("not published")));
}
