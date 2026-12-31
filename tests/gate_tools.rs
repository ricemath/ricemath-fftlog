//! The tool check at the start of `tools/gate.sh` names each missing tool and fails.

use std::path::Path;
use std::process::Command;

fn run_check(tools: &str) -> Option<(bool, String)> {
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1") {
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = format!(". tools/gate_tools.sh; gate_require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(root)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn missing_tool_fails_and_is_named() {
    let Some((ok, err)) = run_check("bash no-such-tool-a no-such-tool-b") else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("MISSING TOOL: no-such-tool-a"));
    assert!(err.contains("MISSING TOOL: no-such-tool-b"));
    assert!(!err.contains("MISSING TOOL: bash"));
}

#[test]
fn present_tools_pass() {
    let Some((ok, err)) = run_check("bash ls") else {
        return;
    };
    assert!(ok, "{err}");
}

#[test]
fn gate_scripts_do_not_skip_for_a_missing_tool() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap_or_default();
    assert!(!text.contains("SKIPPED"));
}
