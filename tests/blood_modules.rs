//! Acceptance checks for the first native Blood modules.
#![cfg(test)]

use std::fs;
use std::path::Path;

#[cfg(test)]
fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect("repository file")
}

#[test]
fn workspace_manifests_and_store_exclusions() {
    // Given the workspace, when inspected, then its manifests and exclusions agree.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    let workspace = read("blood/workspace.blood");
    for item in ["\"fftlog\"", "\"check\"", "toolchain: \"0.0.25\""] {
        assert!(workspace.contains(item), "{item}");
    }
    let library = read("blood/fftlog/package.blood");
    for item in [
        "name: \"ricemath_fftlog\"",
        "version: \"0.1.0\"",
        "caps: []",
    ] {
        assert!(library.contains(item), "{item}");
    }
    assert!(!library.contains("deps:"));
    let check = read("blood/check/package.blood");
    for item in [
        "entry: \"check.main\"",
        "Dep { name: \"ricemath_fftlog\" }",
        "caps: [.Env, .Fs, .Stdio]",
    ] {
        assert!(check.contains(item), "{item}");
    }
    let ignore = read(".gitignore");
    assert!(ignore.lines().any(|line| line == "/blood/.blood/"));
    assert!(ignore.lines().any(|line| line == "/blood/*/.blood/"));
}

#[test]
fn preserve_module_interfaces_and_error_behavior() {
    // Given Rust interfaces, when inspected, then both concrete precisions exist.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    let error = read("blood/fftlog/error.blood");
    for item in [
        "InvalidInput",
        "name: str",
        "reason: str",
        "Length",
        "expected: u64",
        "found: u64",
        "Overflow",
        "function: str",
        "Write",
        "the value does not fit",
        "the writer reported an error",
    ] {
        assert!(error.contains(item), "{item}");
    }
    let complex = read("blood/fftlog/complex.blood");
    for item in [
        "fn Complex.new(re: f64, im: f64)",
        "fn Complex_f32.new_f32(re: f32, im: f32)",
        "re: f64",
        "im: f64",
        "re: f32",
        "im: f32",
    ] {
        assert!(complex.contains(item), "{item}");
    }
    // The modules coefficient and batch are ported: their public functions are there.
    let coefficient = read("blood/fftlog/coefficient.blood");
    for item in [
        "pub fn coefficients(",
        "pub fn coefficients_f32(",
        "pub fn low_ringing_offset(",
        "pub fn low_ringing_offset_f32(",
    ] {
        assert!(coefficient.contains(item), "{item}");
    }
    let batch = read("blood/fftlog/batch.blood");
    for item in [
        "pub fn ln_gamma_batch(",
        "pub fn reciprocal_center_batch(",
        "pub fn low_ringing_offset_batch(",
    ] {
        assert!(batch.contains(item), "{item}");
    }
}

#[test]
fn exercise_native_module_cases() {
    // Given native suites, when inspected, then normal and edge cases are required.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    for name in ["complex", "error"] {
        let text = read(&format!("blood/fftlog/{name}_tests.blood"));
        assert!(text.starts_with("namespace ricemath_fftlog\n"));
        assert!(text.contains("test \""));
        for forbidden in ["@skip", "@target"] {
            assert!(!text.contains(forbidden));
        }
    }
    let text = read("blood/fftlog/complex_tests.blood");
    for item in ["f32", "NAN", "INFINITY", "-0.0", "add", "sub", "mul"] {
        assert!(text.contains(item), "{item}");
    }
}

#[test]
fn keep_library_native_and_capability_free() {
    // Given library files, when scanned, then no foreign or host dependency exists.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    for folder in ["blood/fftlog", "blood/check"] {
        for entry in
            fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).expect("folder")
        {
            let path = entry.expect("entry").path();
            if path.extension().is_none_or(|ext| ext != "blood") {
                continue;
            }
            let text = fs::read_to_string(&path).expect("source");
            let is_manifest = path.file_name().is_some_and(|name| name == "package.blood");
            if !is_manifest && folder == "blood/fftlog" {
                let first_code = text
                    .lines()
                    .find(|line| !line.trim().is_empty() && !line.trim_start().starts_with("//"));
                assert_eq!(
                    first_code,
                    Some("namespace ricemath_fftlog"),
                    "{}: namespace must precede code after source notices",
                    path.display()
                );
            }
            let is_test = path
                .file_stem()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with("_tests"));
            for line in text
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
            {
                assert!(!line.contains("extern"));
                assert!(!line.contains("ffi:"));
                if folder == "blood/fftlog" {
                    if !is_test {
                        assert!(!line.contains("std.sys."));
                    }
                    for name in [
                        "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin",
                        "cos", "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh",
                        "tanh", "cbrt", "hypot", "erf", "erfc",
                    ] {
                        assert!(!line.contains(&format!(".{name}(")), "{line}");
                    }
                }
            }
        }
    }
}

#[test]
fn accept_compiler_fault_record() {
    // Given the fault record, when inspected, then it has the required outline.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    let text = read("blood/COMPILER-BUGS.md");
    assert!(text.starts_with("# Blood compiler faults\n"));
    assert!(!text.contains("<!-- user-page -->"));
    for item in [
        "reproducer",
        "package.blood",
        "commands",
        "blood --version",
        "OS",
        "architecture",
        "Expected",
        "Actual",
        "Workaround",
        "sizes",
    ] {
        assert!(text.contains(item), "{item}");
    }
}

#[test]
fn respect_module_verification_guardrails() {
    // Given native verification, when configured, then resource limits are explicit.
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("Blood repository files are absent from the crate package");
        return;
    }
    let gate = read("blood/gate.sh");
    for item in [
        "shutil.rmtree(output)",
        "shutil.copytree(source, work",
        "ulimit -v 8388608",
        "BLOOD_TOOLCHAIN_AUTO=0",
        "BLOOD_OFFLINE=1",
        "nice -n 10 blood check",
        "nice -n 10 blood lint",
        "nice -n 10 blood test --engine native",
        "--summary \"$BLOOD_EXPECTED\"",
        "nice -n 10 blood build check.main",
    ] {
        assert!(gate.contains(item), "{item}");
    }
    for module in ["complex", "error"] {
        let tests = read(&format!("blood/fftlog/{module}_tests.blood"));
        assert_eq!(
            tests.matches("test \"").count(),
            tests.matches("@timeout(ms: 1000)").count()
        );
    }
}
