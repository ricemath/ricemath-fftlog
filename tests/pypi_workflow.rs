//! Given the wheels workflow and the manifests, when read, then `PyPI` publishing and version 0.1.0 hold.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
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
    assert!(read("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
    assert!(!read("Cargo.lock").contains("0.0.0"));
}
