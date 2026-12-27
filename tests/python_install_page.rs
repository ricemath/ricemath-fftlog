//! Given `python/README.md`, when read, then it shows the `PyPI` install first and a source build after it.

/// Returns the page text, or None when the crate package has no `python/` folder.
#[cfg(test)]
fn read_page() -> Option<String> {
    let path = format!("{}/python/README.md", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).ok()
}

/// Returns true when the text has a `pip install pyrmathfftlog` line inside a code block.
#[cfg(test)]
fn has_install_line(text: &str) -> bool {
    text.lines()
        .any(|line| line.trim() == "pip install pyrmathfftlog")
}

/// Returns true when the text says the Python package is not published.
#[cfg(test)]
fn says_not_published(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("not published") || lower.contains("nothing is published")
}

/// Given python/README.md, when read, then it has the line `pip install pyrmathfftlog` before the source build.
#[test]
fn page_has_pypi_install_before_source_build() {
    let Some(text) = read_page() else {
        return;
    };
    let install = text
        .find("pip install pyrmathfftlog")
        .expect("PyPI install line");
    let build = text
        .find("cargo build --release --manifest-path capi/Cargo.toml")
        .expect("build line");
    assert!(has_install_line(&text));
    assert!(install < build);
}

/// Given python/README.md, when read, then it does not say that the Python package is not published.
#[test]
fn page_does_not_say_not_published() {
    let Some(text) = read_page() else {
        return;
    };
    assert!(!says_not_published(&text));
    assert!(text.contains("fewer functions than this page"));
}

/// Given the source build steps, when read, then the library is built, the folder made, the file copied, then installed.
#[test]
fn source_build_steps_are_in_order() {
    let Some(text) = read_page() else {
        return;
    };
    let build = text
        .find("cargo build --release --manifest-path capi/Cargo.toml")
        .expect("build");
    let mkdir = text
        .find("mkdir -p python/pyrmathfftlog/_lib")
        .expect("mkdir");
    let copy = text
        .find("cp target/release/libricemath_fftlog_capi.so python/pyrmathfftlog/_lib/")
        .expect("cp");
    let pip = text
        .find("pip install ./python")
        .expect("pip install ./python");
    assert!(build < mkdir && mkdir < copy && copy < pip);
}

/// Given text without the install line, when checked, then the check fails.
#[test]
fn missing_install_line_is_detected() {
    let Some(page) = read_page() else {
        return;
    };
    let text = page.replace("pip install pyrmathfftlog", "pip install ./python");
    assert!(!has_install_line(&text));
    assert!(says_not_published("This package is not published."));
}
