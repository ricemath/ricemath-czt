//! Given the `NuGet` workflow and package file, check publish rules and metadata.
use std::{fs, path::Path};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn given_nuget_workflow_when_read_then_only_a_v_tag_publishes_and_actions_are_pinned() {
    let text = fs::read_to_string(root().join(".github/workflows/nuget.yml")).unwrap();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("environment: nuget"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert_eq!(text.matches("environment:").count(), 1);
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
    assert!(text.contains("is not set in the environment nuget"));
    assert!(text.contains("api.nuget.org/v3-flatcontainer/ricemath.czt"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
        "win-arm64",
    ] {
        assert!(text.contains(rid), "{rid}");
    }
    let mut uses = 0;
    for line in text.lines() {
        let Some((_, action)) = line.split_once("uses: ") else {
            continue;
        };
        uses += 1;
        assert!(!action.starts_with("ricemath/"), "{line}");
        let (_, id) = action.split_once('@').expect(line);
        let id = id.split_whitespace().next().unwrap();
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
    }
    assert!(uses >= 5);
}

#[test]
fn given_csproj_when_read_then_it_has_package_fields_and_the_cargo_version() {
    let project = fs::read_to_string(root().join("csharp/src/RiceMath.Czt.csproj")).unwrap();
    let cargo = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let version = cargo
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap();
    for field in [
        format!("<Version>{version}</Version>"),
        "<PackageId>RiceMath.Czt</PackageId>".to_string(),
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>".to_string(),
        "<PackageReadmeFile>README.md</PackageReadmeFile>".to_string(),
        "<RepositoryUrl>https://github.com/ricemath/ricemath-czt</RepositoryUrl>".to_string(),
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>".to_string(),
    ] {
        assert!(project.contains(&field), "{field}");
    }
    assert!(!project.contains("<PackageReference"));
}
