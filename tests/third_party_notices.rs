//! Reads NOTICE, the gate, the wheel, npm and C release files as text and checks that each copy
//! carries the same NOTICE (Given the release files, when they are read, then each names NOTICE).

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// Given NOTICE, when it is read, then it has the marked section and the libm text under MIT.
#[test]
fn notice_has_the_compiled_crate_section_with_libm_under_mit() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(!notice.contains("libm 0.2.16 (MIT OR Apache-2.0)"));
}

/// Given the gate, when it is read, then it runs the notice check and copies NOTICE into python/.
#[test]
fn gate_checks_the_notice_and_copies_it_to_python() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("python3 -I tools/third_party_notices.py --check"));
    assert!(gate.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    assert!(gate.contains("cmp \"$f\" \"python/$f\""));
}

/// Given the wheel workflow, when it copies the licence files, then each copy includes NOTICE.
#[test]
fn every_wheel_copy_includes_notice() {
    let flow = read(".github/workflows/platform-wheels.yml");
    let copies: Vec<&str> = flow
        .lines()
        .filter(|l| l.contains("cp LICENSE-MIT"))
        .collect();
    assert_eq!(copies.len(), 4, "expected four copy lines");
    for line in copies {
        assert!(line.contains("NOTICE"), "{line}");
    }
    assert!(read("python/pyproject.toml").contains("\"NOTICE\"]"));
}

/// Given the npm package, when it is staged and listed, then it has NOTICE as the root file.
#[test]
fn npm_package_has_notice() {
    assert!(read("wasm/build-npm.sh").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    assert!(read("wasm/js/package.json").contains("\"NOTICE\"]"));
}

/// Given the C release, when it is packed, then the archive copies NOTICE with the licences.
#[test]
fn c_archive_has_notice() {
    assert!(
        read(".github/workflows/c-release.yml").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE")
    );
}

/// Given the git ignore file, when it is read, then the staged copies under python/ and wasm/js/ are ignored.
#[test]
fn staged_licence_copies_are_ignored() {
    let ignore = read(".gitignore");
    for name in [
        "python/NOTICE",
        "python/LICENSE-MIT",
        "python/LICENSE-APACHE",
        "wasm/js/NOTICE",
    ] {
        assert!(ignore.lines().any(|l| l == format!("/{name}")), "{name}");
    }
}
