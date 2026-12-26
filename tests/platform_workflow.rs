//! Reads `.github/workflows/platform-tests.yml` as text and runs the Alpine package-finding lines with sh.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CRATE_NAME: &str = "ricemath-fftlog";

fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/.github/workflows/platform-tests.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("workflow file")
}

/// Lines of the Alpine script from the `package_root=` line through the line that exits when the count is wrong.
fn alpine_finder_lines(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with("package_root=\"${CARGO_TARGET_DIR:-target}/package\""))
        .expect("package_root line");
    let end = lines[start..]
        .iter()
        .position(|l| l.contains("expected exactly one .crate file"))
        .expect("exit line")
        + start;
    lines[start..=end].iter().map(ToString::to_string).collect()
}

/// Given n `.crate` files in target/package, when the Alpine finder lines run with sh, then the exit code is 0 only for one file.
fn run_finder(files: usize, label: &str) -> std::process::ExitStatus {
    let mut dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    dir.push(format!("alpine-finder-{label}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("target/package")).expect("package dir");
    for i in 0..files {
        let name = format!("{CRATE_NAME}-0.1.{i}.crate");
        fs::write(dir.join("target/package").join(name), b"x").expect("crate file");
    }
    let script = alpine_finder_lines(&workflow()).join("\n");
    Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(&script)
        .current_dir(&dir)
        .env("CRATE_NAME", CRATE_NAME)
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("sh runs")
}

/// Given zero, one and two `.crate` files, when the Alpine finder runs, then it exits 1, 0 and 1.
#[test]
fn alpine_finder_accepts_exactly_one_crate() {
    assert_eq!(run_finder(0, "none").code(), Some(1));
    assert_eq!(run_finder(1, "one").code(), Some(0));
    assert_eq!(run_finder(2, "two").code(), Some(1));
}

/// Given the Alpine script, when `set -f` is used to split `EXTRA_ARGS`, then `set +f` follows before the package search.
#[test]
fn alpine_star_expansion_is_on_before_the_package_search() {
    let text = workflow();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let search = lines
        .iter()
        .position(|l| l.starts_with("package_root=\"${CARGO_TARGET_DIR:-target}/package\""))
        .expect("package_root line");
    let last_off = lines[..search]
        .iter()
        .rposition(|l| *l == "set -f")
        .expect("set -f before the search");
    assert!(
        lines[last_off..search].contains(&"set +f"),
        "set +f must follow the set -f that splits EXTRA_ARGS"
    );
}

/// Given the emulated job, when its steps are listed, then the binfmt install step comes before the cross test step.
#[test]
fn emulator_is_registered_before_the_tests() {
    let text = workflow();
    let emulated = &text[text.find("\n  emulated:").expect("emulated job")..];
    let install = emulated
        .find("tonistiigi/binfmt --install all")
        .expect("binfmt install step");
    let test_step = emulated
        .find("cross test --release")
        .expect("cross test step");
    assert!(
        install < test_step,
        "the emulator step must come before the tests"
    );
}

/// Given s390x and powerpc64le, when the version step runs, then it fails below major version 8 and when no version is found.
#[test]
fn emulator_version_must_be_eight_or_later() {
    let text = workflow();
    let emulated = &text[text.find("\n  emulated:").expect("emulated job")..];
    assert!(emulated.contains("tonistiigi/binfmt --version"));
    assert!(
        emulated.contains(
            "s390x-unknown-linux-gnu' || matrix.target == 'powerpc64le-unknown-linux-gnu'"
        )
    );
    assert!(emulated.contains("-lt 8"));
    assert!(emulated.contains("no emulator version found"));
}
