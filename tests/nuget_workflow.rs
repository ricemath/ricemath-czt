//! Given the `NuGet` workflow and package file, check that the package is built and not published.
use std::{fs, path::Path};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn given_nuget_workflow_when_read_then_it_uploads_nuget_package_and_has_no_publish_step_or_key() {
    let text = fs::read_to_string(root().join(".github/workflows/nuget.yml")).unwrap();
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("path: target/csharp/pkg/*.nupkg"));
    assert!(text.contains("bash csharp/pack.sh"));
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("branches: ['nuget/**']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("contents: read"));
    assert!(!text.contains("dotnet nuget push"));
    assert!(!text.contains("NUGET_API_KEY"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("api.nuget.org"));
    assert!(!text.contains("nuget push"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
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
    assert!(uses >= 4);
}

#[test]
fn given_gate_when_read_then_the_csharp_step_runs_pack_sh() {
    let text = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(text.contains("bash csharp/pack.sh"));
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
        "<Authors>Kevin J. Rice</Authors>".to_string(),
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>".to_string(),
        "<PackageReadmeFile>README.md</PackageReadmeFile>".to_string(),
        "<RepositoryUrl>https://github.com/ricemath/ricemath-czt</RepositoryUrl>".to_string(),
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>".to_string(),
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>".to_string(),
        "PackagePath=\"runtimes/%(RecursiveDir)%(Filename)%(Extension)\"".to_string(),
    ] {
        assert!(project.contains(&field), "{field}");
    }
    assert!(project.contains("NativeDir"));
    assert!(!project.contains("<PackageReference"));
}
