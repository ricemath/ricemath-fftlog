//! The check of tools/bibliography.py: each failure is proved on a small sample tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let target = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy(&item.path(), &target);
        } else {
            fs::copy(item.path(), target).unwrap();
        }
    }
}

#[cfg(test)]
fn tool(root: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A fresh copy of the base sample, with its generated files written.
#[cfg(test)]
fn sample(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/base");
    let root =
        std::env::temp_dir().join(format!("bibliography-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy(&base, &root);
    assert!(tool(&root, "--write").0);
    root
}

#[cfg(test)]
fn edit(root: &Path, file: &str, change: impl Fn(String) -> String) {
    let path = root.join(file);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, change(text)).unwrap();
}

#[cfg(test)]
fn fails_with(name: &str, file: &str, change: impl Fn(String) -> String, want: &str) {
    let root = sample(name);
    edit(&root, file, change);
    let (ok, text) = tool(&root, "--check");
    assert!(!ok, "check passed, output: {text}");
    assert!(text.contains(want), "want {want:?} in {text:?}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_base_sample_passes() {
    let root = sample("base");
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_new_public_function_without_entry_fails_and_is_named() {
    fails_with(
        "new",
        "src/m.rs",
        |t| t + "\npub fn gamma_new() {}\n",
        "gamma_new: no entry",
    );
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    let none = |t: String| {
        t.replace(
            "locator = \"p. 1\", read = \"direct\"",
            "locator = \"missing\", read = \"none\"",
        )
    };
    fails_with(
        "incomplete",
        "docs/bibliography/functions.toml",
        none,
        "beta: incomplete",
    );
}

#[test]
fn a_gap_name_outside_first_gaps_fails() {
    let root = sample("gap");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace(
            "locator = \"p. 1\", read = \"direct\"",
            "locator = \"missing\", read = \"none\"",
        )
    });
    edit(&root, "docs/missing-citations.txt", |_| {
        "beta\tread none\n".to_string()
    });
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(
        text.contains("beta: not in docs/bibliography/first-gaps.txt"),
        "{text}"
    );
    edit(&root, "docs/bibliography/first-gaps.txt", |_| {
        "beta\n".to_string()
    });
    let (_, text) = tool(&root, "--check");
    assert!(!text.contains("beta: not in"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let root = sample("complete");
    edit(&root, "docs/missing-citations.txt", |_| {
        "alpha\treason\n".to_string()
    });
    edit(&root, "docs/bibliography/first-gaps.txt", |_| {
        "alpha\n".to_string()
    });
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("alpha: complete, so remove it"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let more = |t: String| {
        t + "\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
    };
    fails_with(
        "ghost",
        "docs/bibliography/functions.toml",
        more,
        "ghost: does not exist in src/",
    );
}

#[test]
fn a_ref_that_names_no_work_fails() {
    let bad = |t: String| t.replace("work = \"w1\"", "work = \"nobody\"");
    fails_with(
        "nowork",
        "docs/bibliography/functions.toml",
        bad,
        "beta: ref names no work",
    );
}

#[test]
fn a_via_ref_needs_its_work() {
    let bad = |t: String| t.replace("read = \"direct\"", "read = \"via\"");
    fails_with(
        "via",
        "docs/bibliography/functions.toml",
        bad,
        "beta: read = via needs",
    );
}

#[test]
fn a_missing_heading_fails() {
    let bad = |t: String| t.replace("## beta", "## other");
    fails_with("heading", "docs/methods/m.md", bad, "beta: write a section");
}

#[test]
fn a_direct_ref_needs_a_locator() {
    let bad = |t: String| t.replace("locator = \"p. 1\"", "locator = \"missing\"");
    fails_with(
        "locator",
        "docs/bibliography/functions.toml",
        bad,
        "beta: a direct ref to w1 needs a locator",
    );
}

#[test]
fn a_changed_generated_file_fails() {
    fails_with(
        "generated",
        "src/m.rs",
        |t| t.replace("- Method:", "- Methd:"),
        "m.rs: differs from the generated text",
    );
}

#[test]
fn the_check_writes_the_two_files_that_are_not_in_git() {
    let root = sample("made");
    for file in ["docs/bibliography/works.bib", "docs/pages/bibliography.md"] {
        edit(&root, file, |t| t + "x\n");
    }
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(!bib.ends_with("x\n"));
    fs::remove_file(root.join("docs/pages/bibliography.md")).unwrap();
    assert!(tool(&root, "--check").0);
    assert!(root.join("docs/pages/bibliography.md").is_file());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_spec_may_not_claim_more_than_the_register() {
    let root = sample("spec");
    fs::create_dir_all(root.join("spec")).unwrap();
    let spec = "citations:\n  - source: \"Brent\"\n    work: w1\n    locator: \"p. 1\"\n    read: direct\n";
    fs::write(root.join("spec/m.yaml"), spec).unwrap();
    assert!(tool(&root, "--check").0);
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace("read = \"direct\"", "read = \"none\"")
    });
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(
        text.contains("m.yaml: read direct for w1 says more than the register"),
        "{text}"
    );
    let _ = fs::remove_dir_all(&root);
}
