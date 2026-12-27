//! Runs `tools/check_pages.py` on the repository and on a copy with a page that has no footer.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run_check(base: &std::path::Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(base.join("tools/check_pages.py"))
        .output()
        .expect("python3 runs")
}

#[test]
fn repository_pages_pass_the_check() {
    let out = run_check(&root());
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("user pages: ok"), "{text}");
}

#[test]
fn page_without_footer_fails_and_is_named() {
    let dir = std::env::temp_dir().join(format!("user-pages-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).expect("tools dir");
    fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .expect("copy check");
    fs::write(
        dir.join("README.md"),
        "# t\n\n**Languages:** none\n\n## Release notes\n",
    )
    .expect("page");
    let out = run_check(&dir);
    let text = String::from_utf8_lossy(&out.stderr).to_string();
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
    assert!(text.contains("README.md: missing: LICENSE-MIT"), "{text}");
}

#[test]
fn self_test_of_the_page_check_passes() {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_pages.py"))
        .arg("--self-test")
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "{:?}", out);
}
