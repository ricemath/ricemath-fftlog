//! Given platform-tests.yml (called by release-ci.yml), when read, then each of its three jobs tests the
//! unpacked package, and the native and Alpine jobs check for exactly one .crate file.

use std::fs;

fn jobs() -> (String, String, String) {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../.github/workflows/platform-tests.yml"))
        .expect("workflow");
    let a = text.find("\n  native:").expect("native");
    let b = text.find("\n  musl:").expect("musl");
    let c = text.find("\n  emulated:").expect("emulated");
    (text[a..b].to_string(), text[b..c].to_string(), text[c..].to_string())
}

#[test]
fn release_ci_calls_platform_tests() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../.github/workflows/release-ci.yml"))
        .expect("workflow");
    assert!(text.contains("uses: ./.github/workflows/platform-tests.yml"));
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let (native, musl, emulated) = jobs();
    for job in [&native, &musl, &emulated] {
        assert!(job.contains("cargo package --no-verify --allow-dirty --locked"));
        assert!(job.contains("tar -xzf"));
        assert!(job.contains("package-test"));
    }
    assert!(emulated.contains("cross test --release --target"));
    assert!(emulated.contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_one_crate_file() {
    let (native, musl, _) = jobs();
    for job in [&native, &musl] {
        assert!(job.contains("expected exactly one .crate file"));
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let (native, _, _) = jobs();
    assert!(native.contains("cygpath -u"));
}
