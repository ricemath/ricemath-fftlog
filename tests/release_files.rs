//! Reads the release workflows, `go/` and `docs/release-first.md` as text and checks their rules.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

const FLOWS: [(&str, &str); 3] = [
    (".github/workflows/release.yml", "v*"),
    (".github/workflows/npm.yml", "npm-v*"),
    (".github/workflows/cpan.yml", "perl-v*"),
];

/// Given the three workflows, when `uses:` lines are read, then each pins a full commit id.
#[test]
fn every_action_has_a_full_commit_id() {
    for (path, _) in FLOWS {
        for line in read(path).lines() {
            let t = line.trim_start().trim_start_matches("- ");
            if let Some(rest) = t.strip_prefix("uses:") {
                let spec = rest.split_whitespace().next().expect("spec");
                let (_, id) = spec.split_once('@').expect("action has @");
                assert!(
                    id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{path}: not a full commit id: {spec}"
                );
            }
        }
    }
}

/// Given the three workflows, when read, then none uses `secrets.` and each starts on its own tag.
#[test]
fn no_stored_secret_and_own_tag_only() {
    for (path, tag) in FLOWS {
        let text = read(path);
        assert!(!text.contains("secrets."), "{path} uses a secret");
        assert!(
            text.contains("workflow_dispatch:"),
            "{path} has no manual start"
        );
        let trigger = text
            .lines()
            .find(|l| l.trim_start().starts_with("tags:"))
            .expect("tags line");
        assert!(
            trigger.contains(&format!("\"{tag}\"")) || trigger.contains(&format!("'{tag}'")),
            "{path}: {trigger}"
        );
    }
}

/// Given the workflows, when read, then each publishes only under its tag.
#[test]
fn publish_jobs_need_their_tag() {
    assert!(
        read(".github/workflows/release.yml").contains("if: startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(read(".github/workflows/npm.yml").contains("startsWith(github.ref_name, 'npm-v')"));
    assert!(!read(".github/workflows/cpan.yml").contains("cpan-upload"));
}

/// Given `go/`, when its files are read, then the licence files equal the root files and the path is right.
#[test]
fn go_has_licence_files_and_path() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        let mine = read(&format!("go/{name}"));
        assert!(!mine.is_empty());
        assert_eq!(mine, read(name), "go/{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/fftlog\n"));
}

/// Given `docs/release-first.md`, when read, then it names each registry, its tag and its check.
#[test]
fn release_doc_names_registries_tags_and_checks() {
    let doc = read("docs/release-first.md");
    for needle in [
        "## crates.io",
        "`v<version>`",
        "index.crates.io",
        "## npm",
        "`npm-v<version>`",
        "npm view",
        "## CPAN",
        "`perl-v<version>`",
        "metacpan.org",
        "## Go",
        "`go/v<version>`",
        "pkg.go.dev",
    ] {
        assert!(doc.contains(needle), "missing {needle}");
    }
}
