//! Reads `.github/workflows/c-release.yml` as text and checks its rules.

use std::fs;

fn workflow() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/c-release.yml"
    ))
    .expect("workflow file")
}

fn is_hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Given the workflow, when each `uses:` line is read, then it pins a full commit id.
#[test]
fn every_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap();
            let (name, id) = spec.split_once('@').expect("action has @");
            assert!(is_hex40(id), "not a full commit id: {spec}");
            assert!(!name.starts_with("ricemath/"), "forbidden action: {name}");
            count += 1;
        }
    }
    assert!(count >= 4);
}

/// Given the workflow, when runners are listed, then no retired runner is used.
#[test]
fn no_retired_runner() {
    let text = workflow();
    for bad in ["macos-13", "macos-14"] {
        assert!(!text.contains(bad), "retired runner {bad}");
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(
            text.contains(&format!("target: {target}")),
            "missing {target}"
        );
    }
}

/// Given the workflow, when the triggers are read, then only a tag publishes.
#[test]
fn only_a_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let release = text.split("\n  release:\n").nth(1).expect("release job");
    assert!(
        release
            .contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(release.contains("refs/tags/c-v"));
    // The build job holds no write permission and no release command.
    let build = text.split("\n  release:\n").next().unwrap();
    assert!(!build.contains("contents: write"));
    assert!(!build.contains("gh release"));
    assert!(release.contains("SHA256SUMS"));
}

/// Given the workflow and Cargo.toml files, when names are compared, then they match.
#[test]
fn names_match_cargo_toml() {
    let text = workflow();
    let root = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let capi = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/capi/Cargo.toml")).unwrap();
    assert!(root.contains("name = \"ricemath-fftlog\""));
    assert!(capi.contains("name = \"ricemath-fftlog-capi\""));
    assert!(capi.contains("name = \"ricemath_fftlog_capi\""));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-fftlog-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_fftlog_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_fftlog.h"));
    assert!(!text.contains("roots"));
    let header = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_fftlog.h"
    );
    assert!(fs::metadata(header).is_ok());
}

/// Given the matrix, when its entries are read, then Windows on ARM and the levels v3 and v4 are there.
#[test]
fn matrix_has_arm_windows_and_levels() {
    let text = workflow();
    let build = text.split("\n  release:\n").next().unwrap();
    assert!(build.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert_eq!(build.matches("level: baseline").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("target: {target}\n");
            let hit = build.split("- target: ").any(|e| {
                e.starts_with(&entry[8..])
                    && e.contains(&format!("level: {level}\n"))
                    && e.contains(&format!(
                        "rustflags: -C target-cpu={level} -C target-feature=-fma\n"
                    ))
            });
            assert!(hit, "missing {target} {level}");
        }
    }
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("package=\"${package}-${LEVEL}\""));
}

/// Given the release job, when it counts archives, then it expects ten.
#[test]
fn release_expects_ten_archives() {
    let text = workflow();
    assert!(text.contains("-eq 10"));
    assert!(text.contains("x86_64-pc-windows-msvc-x86-64-v4"));
}
