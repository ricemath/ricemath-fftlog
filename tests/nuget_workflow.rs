//! Reads `.github/workflows/nuget.yml` and `csharp/src/RiceMath.Fftlog.csproj` as text and checks their rules.

use std::fs;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
}

/// Given a program name, when it does not start, then the test prints a SKIP line and returns false;
/// with `RICEMATH_REPO_TESTS=1` a missing program is an error.
fn tool_present(name: &str) -> bool {
    if Command::new(name).arg("--version").output().is_ok() {
        return true;
    }
    assert!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "{name} is not installed"
    );
    println!("SKIP: {name} is not installed");
    false
}

/// Given nuget.yml, when each `uses:` line is read, then it pins a full commit id and names no `ricemath/` action.
#[test]
fn every_action_has_a_full_commit_id() {
    let text = read(".github/workflows/nuget.yml");
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap();
            let (name, id) = spec.split_once('@').expect("action has @");
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{spec}"
            );
            assert!(!name.starts_with("ricemath/"), "forbidden action: {name}");
            count += 1;
        }
    }
    assert!(count >= 4);
}

/// Given nuget.yml, when it is read, then it uploads the artifact nuget-package and has no publish step and no key.
#[test]
fn workflow_uploads_the_package_and_publishes_nothing() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    for banned in [
        "publish:",
        "secrets.",
        "API_KEY",
        "dotnet nuget push",
        "environment:",
    ] {
        assert!(!text.contains(banned), "found {banned}");
    }
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(rid), "missing {rid}");
    }
}

/// Given tools/gate.sh and csharp/pack.sh, when read, then the gate runs the pack script and the script replays the package.
#[test]
fn gate_runs_the_pack_script() {
    assert!(read("tools/gate.sh").contains("bash csharp/pack.sh"));
    let pack = read("csharp/pack.sh");
    assert!(pack.contains("RiceMath.Fftlog.$version.nupkg"));
    assert!(pack.contains("PackageReplay.dll"));
}

/// Given the csproj, when it is read, then it has the package fields and no package dependency.
#[test]
fn csproj_has_package_fields() {
    let text = read("csharp/src/RiceMath.Fftlog.csproj");
    for field in [
        "<PackageId>RiceMath.Fftlog</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-fftlog</RepositoryUrl>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<GenerateDocumentationFile>true",
    ] {
        assert!(text.contains(field), "missing {field}");
    }
    assert!(!text.contains("PackageReference"));
}

/// Given each C# project, when `MSBuild` evaluates it, then compilation stays in the invoking process.
#[test]
fn csharp_builds_do_not_use_a_shared_compiler() {
    if !tool_present("dotnet") {
        return;
    }
    for project in [
        "csharp/src/RiceMath.Fftlog.csproj",
        "csharp/tests/RiceMath.Fftlog.Tests.csproj",
        "csharp/package-tests/RiceMath.Fftlog.PackageTests.csproj",
    ] {
        let output = Command::new("dotnet")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["msbuild", project, "-getProperty:UseSharedCompilation"])
            .env("DOTNET_NOLOGO", "1")
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .output()
            .expect("evaluate C# build properties");
        assert!(
            output.status.success(),
            "{project}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "false",
            "{project} must compile within the caller's filesystem permissions"
        );
    }
}
