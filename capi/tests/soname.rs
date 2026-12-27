//! Given a Linux build, when the shared library is read, then its SONAME is the short name, and a program
//! linked with the full path of the file needs only that short name.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_fftlog_capi.so";

/// Finds the built shared library next to the test executable's profile folder, or in the release folder.
fn built_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    // The executable is target/<profile>/deps/<test>, so the profile folder is two levels up.
    let profile = exe.ancestors().nth(2).expect("profile folder").to_path_buf();
    let target = profile.parent().expect("target folder").to_path_buf();
    let candidates = [
        profile.join(SHORT),
        target.join("release").join(SHORT),
        target.join("debug").join(SHORT),
    ];
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("build the library first: cargo build -p ricemath-fftlog-capi"))
}

fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d failed on {path:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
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
    let sonames = tagged(&dynamic_section(&lib), "(SONAME)");
    assert_eq!(sonames, vec![SHORT.to_string()]);
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = built_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let src = dir.join("soname_main.c");
    let exe = dir.join("soname_main");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write the test program");
    // --no-as-needed keeps the library in the NEEDED list even though the program does not use it.
    let status = Command::new("cc")
        .arg("-Wl,--no-as-needed")
        .arg(&src)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .expect("cc runs");
    assert!(status.success(), "cc failed to link the test program");
    let needed = tagged(&dynamic_section(&exe), "(NEEDED)");
    assert!(needed.contains(&SHORT.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED names a folder: {needed:?}"
    );
}
