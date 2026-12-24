//! Given the release workflows and Go files, check tags, pins, secrets and licence files.
use std::{fs, path::Path};

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

#[test]
fn given_three_workflows_when_read_then_no_registry_secret_and_own_tag_only() {
    for (file, tag) in [
        ("release.yml", "tags: [\"v*\"]"),
        ("npm.yml", "tags: ['npm-v*']"),
        ("cpan.yml", "tags: [\"perl-v*\"]"),
    ] {
        let text = read(&format!(".github/workflows/{file}"));
        assert!(!text.contains("secrets."), "{file}");
        assert!(text.contains(tag), "{file}");
        assert!(text.contains("workflow_dispatch:"), "{file}");
        for line in text.lines().filter(|l| l.contains("uses:")) {
            let id = line.split('@').nth(1).unwrap();
            assert!(
                id.len() >= 40 && id[..40].chars().all(|c| c.is_ascii_hexdigit()),
                "{line}"
            );
        }
    }
}

#[test]
fn given_go_folder_when_read_then_licences_equal_root_and_path_is_set() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(read(name), read(&format!("go/{name}")), "{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/czt\n"));
}

#[test]
fn given_release_doc_when_read_then_it_names_each_registry_tag_and_check() {
    let text = read("docs/release-first.md");
    for word in [
        "crates.io",
        "npm",
        "CPAN",
        "Go",
        "`v<version>`",
        "`npm-v<version>`",
        "`perl-v<version>`",
        "Check:",
    ] {
        assert!(text.contains(word), "{word}");
    }
}
