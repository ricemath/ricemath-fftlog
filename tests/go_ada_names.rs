//! The final names and fixed fields of the Go module and of the Ada package. A Go user imports
//! `ricemath.com/fftlog`, and the Ada index needs fixed author fields. A change of one of them
//! breaks users after the first release, so this test fails when one of them differs.

use std::fs;
use std::path::Path;

/// True when the Go module and the Ada crate are in this package. The packaged crate has neither.
#[cfg(test)]
fn present() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let here = root.join("go/go.mod").is_file() && root.join("ada/alire.toml").is_file();
    if !here {
        println!("skipped: go/ or ada/ is not in this package");
    }
    here
}

#[cfg(test)]
fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn go_module_path_and_package_name_are_final() {
    if !present() {
        return;
    }
    let gomod = read("go/go.mod");
    assert!(
        gomod.lines().next() == Some("module ricemath.com/fftlog"),
        "go/go.mod must start with `module ricemath.com/fftlog`:\n{gomod}"
    );
    assert!(
        gomod.lines().any(|line| line == "go 1.24"),
        "go/go.mod must say `go 1.24`:\n{gomod}"
    );
    let doc = read("go/doc.go");
    assert!(
        doc.lines().any(|line| line == "package fftlog"),
        "go/doc.go must hold `package fftlog`"
    );
    assert!(
        doc.contains("// Package fftlog calculates"),
        "go/doc.go must start the package comment with `// Package fftlog calculates`"
    );
}

#[test]
fn go_has_one_package_comment() {
    if !present() {
        return;
    }
    let base = read("go/fftlog.go");
    assert!(
        !base.contains("// Package fftlog"),
        "the package comment belongs to go/doc.go only"
    );
}

#[test]
fn go_readme_names_module_and_package() {
    if !present() {
        return;
    }
    let readme = read("go/README.md");
    assert!(
        readme.contains("Module path: `ricemath.com/fftlog`. Package name: `fftlog`."),
        "go/README.md must name the module path and the package name"
    );
}

#[test]
fn ada_crate_fields_are_final() {
    if !present() {
        return;
    }
    let alire = read("ada/alire.toml");
    let expected = [
        "name = \"ricemath_fftlog\"",
        "version = \"0.1.0\"",
        "licenses = \"MIT OR Apache-2.0\"",
        "website = \"https://ricemath.com/fftlog\"",
        "authors = [\"Kevin J. Rice\"]",
    ];
    for line in expected {
        assert!(
            alire.lines().any(|l| l == line),
            "ada/alire.toml must hold the line `{line}`"
        );
    }
}
