//! Tests of the check of the user pages (`tools/check_pages.py`).

use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(name: &str) -> String {
    std::fs::read_to_string(root().join(name)).expect("page is readable")
}

/// Run `faults(label, text)` of the check without running its `main`.
fn faults(label: &str, text: &str) -> Output {
    let code = "import sys\n\
        path = sys.argv[1]\n\
        src = open(path, encoding='utf-8').read().rsplit('\\nmain()', 1)[0]\n\
        ns = {'__file__': path}\n\
        exec(compile(src, path, 'exec'), ns)\n\
        print('\\n'.join(ns['faults'](sys.argv[2], sys.argv[3])))\n";
    Command::new("python3")
        .current_dir(root())
        .args(["-I", "-c", code, "tools/check_pages.py", label, text])
        .output()
        .expect("python3 runs")
}

#[test]
fn check_passes_on_the_repository_and_counts_the_pages() {
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "tools/check_pages.py"])
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.starts_with("user pages: ok, "), "{text}");
}

#[test]
fn check_fails_for_a_page_without_the_footer_and_names_it() {
    let page = read("README.md");
    let cut = page.rfind("\n---\n").expect("README.md has a footer");
    let without = &page[..cut];
    let out = faults("README.md", without);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
    assert!(text.contains("README.md: missing: LICENSE-MIT"), "{text}");
    let good = faults("README.md", &page);
    assert_eq!(String::from_utf8_lossy(&good.stdout).trim(), "");
}

#[test]
fn check_fails_for_text_about_the_work_on_the_repository() {
    let page = format!("{}\nSee PLAN.md and dev-001.\n", read("README.md"));
    let text = String::from_utf8_lossy(&faults("README.md", &page).stdout).to_string();
    assert!(
        text.contains("README.md: not for a user page: PLAN.md"),
        "{text}"
    );
    assert!(
        text.contains("README.md: not for a user page: dev-001"),
        "{text}"
    );
}

#[test]
fn readme_has_the_sections_and_no_text_about_the_work() {
    let page = read("README.md");
    assert!(page.starts_with("# ricemath-czt\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(page.contains(part), "README.md lacks {part}");
    }
    assert!(page.contains("cargo add ricemath-czt"));
    assert!(page.contains("docs/pages/functions.md"));
    for banned in ["PLAN.md", "## Status", "factory", "dev-0"] {
        assert!(!page.contains(banned), "README.md has {banned}");
    }
}

#[test]
fn quick_start_program_is_the_example_and_prints_its_output() {
    let page = read("README.md");
    let program = read("examples/quick_start.rs");
    let body = program
        .split_once("use ricemath_czt")
        .expect("example has a use line")
        .1;
    assert!(page.contains(&format!("use ricemath_czt{body}")));
    assert!(page.contains("out[0] = 2.000\nout[1] is zero: true\n"));
}

#[test]
fn language_line_links_the_page_of_each_new_language() {
    for (name, page) in [
        ("Kotlin", "kotlin/README.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
    ] {
        assert!(
            read("README.md").contains(&format!(
                "[{name}](https://github.com/ricemath/ricemath-czt/blob/main/{page})"
            )),
            "{name}"
        );
        assert!(!read("README.md").contains(&format!("[{name} (under construction)]")));
        // The Kotlin, PHP and Swift packages are done: their pages no longer carry the marker.
        let in_preparation = read(page).contains("<!-- package: in preparation -->");
        assert_eq!(
            in_preparation,
            !matches!(name, "Kotlin" | "PHP" | "Swift"),
            "{name}"
        );
    }
}
