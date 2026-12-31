//! Runs the emulator version step text of `.github/workflows/platform-tests.yml` with a `docker` stand-in.

#![cfg(all(test, unix))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Lines of the version step, from the `out=` line through the line that prints the found version.
fn version_step_lines() -> Vec<String> {
    let text = fs::read_to_string(format!(
        "{}/.github/workflows/platform-tests.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("workflow file");
    let lines: Vec<String> = text.lines().map(|l| l.trim().to_string()).collect();
    let start = lines
        .iter()
        .position(|l| {
            l.starts_with("out=\"$(docker run --rm --privileged tonistiigi/binfmt --version")
        })
        .expect("version line");
    let end = lines[start..]
        .iter()
        .position(|l| l.starts_with("echo \"emulator version"))
        .expect("version echo line")
        + start;
    lines[start..=end].to_vec()
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("binfmt-version-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// Writes a `docker` stand-in that prints `message` to standard error and nothing to standard output.
fn write_docker(dir: &Path, message: &str) {
    let stub = dir.join("docker");
    fs::write(&stub, format!("#!/bin/sh\necho '{message}' >&2\nexit 0\n")).expect("stand-in");
    let mut perms = fs::metadata(&stub).expect("meta").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    fs::set_permissions(&stub, perms).expect("chmod");
}

fn run_step(dir: &Path) -> std::process::Output {
    let script = dir.join("step.sh");
    let mut body = String::from("set -e\n");
    for line in version_step_lines() {
        body.push_str(&line);
        body.push('\n');
    }
    fs::write(&script, body).expect("script");
    Command::new("bash")
        .arg(&script)
        .env("PATH", format!("{}:/usr/bin:/bin", dir.display()))
        .output()
        .expect("bash")
}

/// Given a docker stand-in that writes the version to standard error, when the step runs, then it reads the version and succeeds.
#[test]
fn version_on_standard_error_is_read() {
    let dir = scratch_dir("stderr");
    write_docker(&dir, "binfmt version 8.1.5");
    let out = run_step(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "step failed: {stdout}");
    assert!(stdout.contains("emulator version 8.1.5"), "{stdout}");
}

/// Given a docker stand-in that writes nothing, when the step runs, then it fails.
#[test]
fn silent_docker_makes_the_step_fail() {
    let dir = scratch_dir("silent");
    write_docker(&dir, "");
    let out = run_step(&dir);
    assert!(
        !out.status.success(),
        "step must fail when no version is printed"
    );
}

/// Given a docker stand-in that writes a version below 8, when the step runs, then it fails.
#[test]
fn old_version_makes_the_step_fail() {
    let dir = scratch_dir("old");
    write_docker(&dir, "binfmt version 7.0.0");
    let out = run_step(&dir);
    assert!(
        !out.status.success(),
        "step must fail below major version 8"
    );
}
