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

fn workflow_files() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out
}

/// Split a workflow into its jobs: text under the `jobs:` key, cut at each two-space key.
fn jobs_of(text: &str) -> Vec<(String, String)> {
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            jobs.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let (true, Some(last)) = (in_jobs, jobs.last_mut()) {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    jobs
}

#[test]
fn given_workflow_with_undefined_lib_name_when_read_then_it_fails_and_names_it() {
    for (file, text) in workflow_files() {
        let mut rest = text.as_str();
        while let Some(at) = rest.find("LIB_") {
            let name: String = rest[at..]
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            let defined = text.contains(&format!("{name}:"));
            assert!(defined, "{file}: {name} is used and never defined");
            rest = &rest[at + name.len()..];
        }
    }
}

#[test]
fn given_job_with_cpanm_pytest_or_java_when_read_then_an_earlier_step_installs_it() {
    for (file, text) in workflow_files() {
        for (job, body) in jobs_of(&text) {
            let first = |needle: &str| body.find(needle);
            if let Some(call) = first("cpanm --") {
                let install = first("install -y cpanminus");
                assert!(
                    install.is_some_and(|i| i < call),
                    "{file}/{job}: cpanm not installed first"
                );
                assert!(
                    body.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{file}/{job}: PERL5LIB"
                );
            }
            if let Some(call) = first("pytest") {
                let install = first("pip install").or_else(|| first("pytest"));
                assert!(
                    install.is_some_and(|i| i <= call),
                    "{file}/{job}: pytest not installed"
                );
            }
            let uses_java = body.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with("javac ")
                    || t.starts_with("java ")
                    || t.starts_with("mvn ")
                    || t.contains("$(find") && t.contains("javac")
            });
            if uses_java {
                let setup = first("actions/setup-java@");
                let call = body
                    .find("javac ")
                    .or_else(|| body.find("mvn "))
                    .or_else(|| body.find("java "));
                assert!(
                    setup.is_some() && setup < call,
                    "{file}/{job}: no setup-java before Java use"
                );
            }
        }
    }
}

#[test]
fn given_maven_workflow_when_read_then_java_comes_only_from_setup_java() {
    let text = read(".github/workflows/maven.yml");
    assert!(
        !text.contains("JAVA_HOME_"),
        "a runner image JAVA_HOME name is used"
    );
}
