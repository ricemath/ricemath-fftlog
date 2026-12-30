//! The final names and fixed fields of the Go module and of the Ada package. A Go user imports
//! `ricemath.com/fftlog`, and the Ada index needs fixed author fields. A change of one of them
//! breaks users after the first release, so this test fails when one of them differs.

use std::fs;
use std::path::Path;

#[cfg(test)]
fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn go_module_path_and_package_name_are_final() {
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
    let base = read("go/fftlog.go");
    assert!(
        !base.contains("// Package fftlog"),
        "the package comment belongs to go/doc.go only"
    );
}

#[test]
fn go_readme_names_module_and_package() {
    let readme = read("go/README.md");
    assert!(
        readme.contains("Module path: `ricemath.com/fftlog`. Package name: `fftlog`."),
        "go/README.md must name the module path and the package name"
    );
}

#[test]
fn ada_crate_fields_are_final() {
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
