//! Exposes Cargo target triples to the SONAME test.

fn main() {
    println!(
        "cargo:rustc-env=FFTLOG_TARGET_TRIPLE={}",
        std::env::var("TARGET").unwrap_or_default()
    );
    println!(
        "cargo:rustc-env=FFTLOG_HOST_TRIPLE={}",
        std::env::var("HOST").unwrap_or_default()
    );
}
