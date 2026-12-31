//! Exposes Cargo target triples to the SONAME test.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libricemath_fftlog_capi.so");
    }
    println!(
        "cargo:rustc-env=FFTLOG_TARGET_TRIPLE={}",
        std::env::var("TARGET").unwrap_or_default()
    );
    println!(
        "cargo:rustc-env=FFTLOG_HOST_TRIPLE={}",
        std::env::var("HOST").unwrap_or_default()
    );
}
