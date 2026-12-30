//! Given the wheels workflow and the manifests, when read, then `PyPI` publishing and version 0.1.0 hold.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
}

/// The text of a joined file, made at run time by `tools/parts.py --show` (it is not in git).
#[cfg(test)]
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8")
}

/// Given wheels.yml, when read, then only a `py-v*` tag or a manual start runs it.
#[test]
fn wheels_start_on_py_tags() {
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("- 'py-v*'"));
    assert!(!text.contains("- 'v*'"));
    assert!(text.contains("workflow_dispatch:"));
}

/// Given wheels.yml, when the publish job is read, then it uses `pypi` and `id-token: write` on `py-v` tags only.
#[test]
fn publish_job_is_gated() {
    let text = read(".github/workflows/wheels.yml");
    let (before, job) = text.split_once("\n  publish:\n").expect("publish job");
    assert!(before.contains("\n  build:\n"));
    assert!(job.contains("needs: build"));
    assert!(job.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(job.contains("environment: pypi"));
    assert!(job.contains("id-token: write"));
    assert!(job.contains("pypa/gh-action-pypi-publish@ed0c53931b1dc9bd32cbe73a98c7f6766f8a527e"));
}

/// Given the manifests, when read, then the version is 0.1.0 and the root crate may publish.
#[test]
fn version_is_0_1_0() {
    let root = read("Cargo.toml");
    assert!(root.contains("version = \"0.1.0\""));
    assert!(!root.contains("publish = false"));
    assert!(root.contains("include = ["));
    assert!(read("python/pyproject.toml").contains("version = \"0.1.0\""));
    assert!(joined("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
    assert!(!read("Cargo.lock").contains("0.0.0"));
}

/// Given each file in .github/workflows/, when its `uses:` lines are read, then none names a ricemath repository
/// and each action has a 40-character commit id.
#[test]
fn uses_lines_are_local_or_pinned() {
    let dir = format!("{}/.github/workflows", env!("CARGO_MANIFEST_DIR"));
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        let text = std::fs::read_to_string(&path).expect("file");
        for line in text.lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(value) = t.strip_prefix("uses:") else {
                continue;
            };
            let value = value.split('#').next().unwrap_or("").trim();
            seen += 1;
            assert!(!value.contains("ricemath"), "{}: {value}", path.display());
            if value.starts_with("./") {
                continue;
            }
            let (_, id) = value.split_once('@').expect("commit id");
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{}: {value}",
                path.display()
            );
        }
    }
    assert!(seen > 0);
}

/// Given wheels.yml and release-ci.yml, when read, then they call the files of this repository.
#[test]
fn callers_use_own_workflows() {
    assert!(
        read(".github/workflows/wheels.yml")
            .contains("uses: ./.github/workflows/platform-wheels.yml")
    );
    assert!(
        read(".github/workflows/release-ci.yml")
            .contains("uses: ./.github/workflows/platform-tests.yml")
    );
}
