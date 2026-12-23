//! Reads `.github/workflows/maven.yml` and `java/pom.xml` as text and checks their rules.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
}

/// Given maven.yml, when each `uses:` line is read, then it pins a full commit id and names no `ricemath/` action.
#[test]
fn every_action_has_a_full_commit_id() {
    let text = read(".github/workflows/maven.yml");
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap();
            let (name, id) = spec.split_once('@').expect("action has @");
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{spec}"
            );
            assert!(!name.starts_with("ricemath/"), "forbidden action: {name}");
            count += 1;
        }
    }
    assert!(count >= 4);
}

/// Given maven.yml, when the triggers and jobs are read, then only a `v*` tag publishes, from `maven-central`.
#[test]
fn only_a_version_tag_publishes() {
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let publish = text.split("\n  publish:\n").nth(1).expect("publish job");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(publish.contains("environment: maven-central"));
    assert!(publish.contains("is not set"));
    assert!(publish.contains("already on Maven Central"));
    let before = text.split("\n  publish:\n").next().unwrap();
    assert!(!before.contains("environment: maven-central"));
    for platform in ["linux-x86_64", "macos-aarch64", "windows-x86_64"] {
        assert!(text.contains(platform), "missing {platform}");
    }
}

/// Given pom.xml, when it is read, then it has the Central fields and the version of Cargo.toml.
#[test]
fn pom_has_central_fields_and_cargo_version() {
    let pom = read("java/pom.xml");
    for tag in [
        "<groupId>com.ricemath</groupId>",
        "<artifactId>ricemath-fftlog</artifactId>",
        "<name>",
        "<description>",
        "<url>https://ricemath.com</url>",
        "<licenses>",
        "<developers>",
        "<scm>",
        "maven-source-plugin",
        "maven-javadoc-plugin",
    ] {
        assert!(pom.contains(tag), "missing {tag}");
    }
    assert!(pom.contains("MIT") && pom.contains("Apache"));
    assert!(!pom.contains("<dependencies>"));
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.strip_suffix('"'))
        .expect("version");
    assert!(pom.contains(&format!("<version>{version}</version>")));
}
