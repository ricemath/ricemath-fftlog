//! Given a Linux build, when the shared library is read, then its SONAME is the short name, and a program
//! linked with the full path of the file needs only that short name.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_fftlog_capi.so";

/// Returns the built shared library in the release folder, or else in the debug folder, of the target folder.
fn built_library() -> PathBuf {
    // CARGO_TARGET_TMPDIR is target/tmp, so the folder two levels up is the target folder.
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("..");
    let release = target.join("release").join(SHORT);
    if release.is_file() {
        return release;
    }
    target.join("debug").join(SHORT)
}

/// Returns the output of `readelf -d` for a file, or an empty text when readelf cannot run.
fn dynamic_section(path: &Path) -> String {
    let out = Command::new("readelf").arg("-d").arg(path).output();
    match out {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        _ => String::new(),
    }
}

/// Returns the text between the brackets on each line that has the given tag, such as "(SONAME)".
fn tagged(text: &str, tag: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.find(']')?;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = built_library();
    assert!(
        lib.is_file(),
        "build the library first: cargo build -p ricemath-fftlog-capi"
    );
    let sonames = tagged(&dynamic_section(&lib), "(SONAME)");
    assert_eq!(sonames, vec![SHORT.to_string()]);
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = built_library();
    assert!(
        lib.is_file(),
        "build the library first: cargo build -p ricemath-fftlog-capi"
    );
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let src = dir.join("soname_main.c");
    let exe = dir.join("soname_main");
    let written = std::fs::write(&src, "int main(void) { return 0; }\n");
    assert!(written.is_ok(), "the test program is written");
    // --no-as-needed keeps the library in the NEEDED list even though the program does not use it.
    let status = Command::new("cc")
        .arg("-Wl,--no-as-needed")
        .arg(&src)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status();
    assert!(
        status.is_ok_and(|s| s.success()),
        "cc links the test program"
    );
    let needed = tagged(&dynamic_section(&exe), "(NEEDED)");
    assert!(needed.contains(&SHORT.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED names a folder: {needed:?}"
    );
}
