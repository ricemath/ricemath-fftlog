//! Given a Linux build, when the shared library is read, then its SONAME is the short name, and a program
//! linked with the full path of the file needs only that short name.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_fftlog_capi.so";

/// Returns the built shared library from the configured target or release folders.
fn built_library() -> Option<PathBuf> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        },
        PathBuf::from,
    );
    let triple = env!("FFTLOG_TARGET_TRIPLE");
    let candidates = [
        target.join(SHORT),
        target.join(triple).join(SHORT),
        target.join("release").join(SHORT),
        target.join("release").join(triple).join(SHORT),
        target.join(triple).join("release").join(SHORT),
        target.join("debug").join(SHORT),
        target.join("debug").join(triple).join(SHORT),
        target.join(triple).join("debug").join(SHORT),
        PathBuf::from("release").join(SHORT),
    ];
    candidates.into_iter().find(|path| path.is_file())
}

/// Ends when this platform does not produce a shared library or runs under emulation.
fn unavailable_is_expected() -> bool {
    cfg!(target_env = "musl") || env!("FFTLOG_TARGET_TRIPLE") != env!("FFTLOG_HOST_TRIPLE")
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
    let Some(lib) = built_library() else {
        if unavailable_is_expected() {
            println!("shared library is not built for this target; SONAME check skipped");
            return;
        }
        panic!("build the library first: cargo build -p ricemath-fftlog-capi");
    };
    let sonames = tagged(&dynamic_section(&lib), "(SONAME)");
    assert_eq!(sonames, vec![SHORT.to_string()]);
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let Some(lib) = built_library() else {
        if unavailable_is_expected() {
            println!("shared library is not built for this target; SONAME check skipped");
            return;
        }
        panic!("build the library first: cargo build -p ricemath-fftlog-capi");
    };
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
