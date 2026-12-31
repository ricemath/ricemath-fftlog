//! Check guide links, executable examples, and rejection of wrong printed results.

#![cfg(test)]

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
fn repository_guides() -> Option<std::path::PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        writeln!(
            std::io::stderr(),
            "Guide folder absent; skip repository page checks"
        )
        .ok();
        return None;
    }
    Some(root.to_path_buf())
}

#[test]
fn guide_index_links_complete_examples() {
    let Some(root) = repository_guides() else {
        return;
    };
    let index = fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    assert!(index.contains("(numbers-with-an-uncertainty.md)"));
    let mut count = 0;
    for part in index.split("](").skip(1) {
        let target = part.split(')').next().unwrap();
        if target.contains('/') || target == "numbers-with-an-uncertainty.md" {
            continue;
        }
        let page = fs::read_to_string(root.join("docs/guide").join(target)).unwrap();
        for required in [
            "```rust\n",
            "fn main()",
            "```python\n",
            "```text\n",
            "## Inputs",
            "## Errors",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(required), "{target}: missing {required}");
        }
        assert!(page.lines().count() <= 75, "{target}: too long");
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn guide_examples_run_and_wrong_results_fail() {
    let Some(root) = repository_guides() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("guide-results-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for item in fs::read_dir(root.join("docs/guide")).unwrap() {
        let item = item.unwrap();
        fs::copy(item.path(), dir.join(item.file_name())).unwrap();
    }
    let page = dir.join("make-a-logarithmic-grid.md");
    let original = fs::read_to_string(&page).unwrap();
    assert!(original.contains("2.000000 m"));
    assert!(original.contains("print(f\"{radius:.6f} m\")"));
    let cases = [
        (original.clone(), true, "results match"),
        (
            original.replace("2.000000 m", "9.000000 m"),
            false,
            "9.000000 m",
        ),
        (
            original.replace(
                "print(f\"{radius:.6f} m\")",
                "print(f\"{radius + 1:.6f} m\")",
            ),
            false,
            "python.actual",
        ),
        (
            original.replace("```python", "```text"),
            false,
            "needs one Rust, Python",
        ),
    ];
    for (content, success, message) in cases {
        fs::write(&page, content).unwrap();
        let output = Command::new("bash")
            .arg(root.join("tools/check_guides.sh"))
            .arg(&dir)
            .current_dir(&root)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stdout).to_string()
            + &String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), success, "{text}");
        assert!(text.contains(message), "{text}");
    }
    fs::remove_dir_all(dir).unwrap();
}
