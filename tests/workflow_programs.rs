//! Reads the workflows as text: each used `$LIB_` name is defined, and each program that a job
//! installs by hand or through a setup step is installed before its first call.

use std::fs;

fn workflows() -> Vec<(String, String)> {
    let dir = format!("{}/.github/workflows", env!("CARGO_MANIFEST_DIR"));
    // The unpacked crate holds no workflow folder: there is nothing to read.
    if !std::path::Path::new(&dir).is_dir() {
        return Vec::new();
    }
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).expect("workflow folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            all.push((name, fs::read_to_string(&path).expect("read")));
        }
    }
    all.sort();
    all
}

/// Split a workflow into its jobs: the text after each two-space job key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let Some((_, body)) = text.split_once("\njobs:\n") else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_key {
            out.push((line.trim().to_owned(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if &bytes[i..i + 4] == b"LIB_"
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            names.push(text[i..j].to_owned());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

/// Given a workflow with an undefined `LIB_` name, when the test runs, then it fails and names it.
#[test]
fn every_used_lib_name_is_defined() {
    for (file, text) in workflows() {
        for name in lib_names(&text) {
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{name}:")));
            assert!(defined, "{file}: {name} is used and not defined");
        }
    }
}

/// Given each job that calls `cpanm`, when it is read, then an earlier step installs it and sets `PERL5LIB`.
#[test]
fn cpanm_is_installed_before_use() {
    for (file, text) in workflows() {
        for (job, body) in jobs(&text) {
            let Some(call) = body.find("cpanm --") else {
                continue;
            };
            let install = body.find("apt-get install -y cpanminus");
            assert!(
                install.is_some_and(|i| i < call),
                "{file}/{job}: cpanm is not installed first"
            );
            let env = body.find("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
            assert!(
                env.is_some_and(|i| i < call),
                "{file}/{job}: PERL5LIB is not set first"
            );
        }
    }
}

/// Given each job that calls `pytest`, when it is read, then an earlier line installs it.
#[test]
fn pytest_is_installed_before_use() {
    for (file, text) in workflows() {
        for (job, body) in jobs(&text) {
            let Some(call) = body.find("-m pytest") else {
                continue;
            };
            let install = body.find("pip install pytest");
            assert!(
                install.is_some_and(|i| i < call),
                "{file}/{job}: pytest is not installed first"
            );
        }
    }
}

/// Given each job with `javac`, `java` or `mvn`, when it is read, then an earlier step is setup-java and no job names an architecture variable.
#[test]
fn java_jobs_use_setup_java() {
    for (file, text) in workflows() {
        assert!(
            !text.contains("JAVA_HOME_"),
            "{file}: names a JAVA_HOME_ variable"
        );
        for (job, body) in jobs(&text) {
            let calls = ["javac ", "java --", "mvn "]
                .iter()
                .filter_map(|p| body.find(p))
                .min();
            let Some(call) = calls else { continue };
            let setup = body.find("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961");
            assert!(
                setup.is_some_and(|i| i < call),
                "{file}/{job}: no setup-java before Java"
            );
            assert!(
                body.contains("java-version: '25'"),
                "{file}/{job}: java-version"
            );
        }
    }
}
