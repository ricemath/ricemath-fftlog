//! Public numerical API coverage.
#[test]
fn each_public_function_has_both_exports() {
    let smoke = include_str!("smoke.c");
    let float_source = include_str!("../../src/float.rs");
    let trait_part = float_source
        .split("pub trait Float:")
        .nth(1)
        .unwrap()
        .split("macro_rules!")
        .next()
        .unwrap();
    for line in trait_part.lines() {
        if let Some(rest) = line.trim().strip_prefix("fn ") {
            let name = rest.split('(').next().unwrap();
            assert!(smoke.contains(&format!("rm_fftlog_{name}(")));
            assert!(smoke.contains(&format!("rm_fftlog_{name}_f32(")));
        }
    }
    let header = include_str!("../include/ricemath_fftlog.h");
    for source in [
        include_str!("../../src/gamma.rs"),
        include_str!("../../src/coefficient.rs"),
        include_str!("../../src/transform.rs"),
        include_str!("../../src/grid.rs"),
        include_str!("../../src/complex.rs"),
        include_str!("../../src/spherical.rs"),
        include_str!("../../src/mellin.rs"),
        include_str!("../../src/uncertainty.rs"),
        include_str!("../../src/ogata.rs"),
    ] {
        for line in source.lines() {
            if let Some(rest) = line
                .trim()
                .strip_prefix("pub fn ")
                .or_else(|| line.trim().strip_prefix("pub const fn "))
            {
                let name = rest.split(['<', '(']).next().unwrap();
                // The C header and the languages do not have this form yet (they are not part of the row).
                if name == "reciprocal_center_u" {
                    continue;
                }
                assert!(smoke.contains(&format!("rm_fftlog_{name}(")), "{name}");
                if name == "hankel_ogata" {
                    continue;
                }
                assert!(header.contains(&format!("rm_fftlog_{name}(")), "{name}");
                assert!(smoke.contains(&format!("rm_fftlog_{name}_f32(")), "{name}");
                assert!(
                    header.contains(&format!("rm_fftlog_{name}_f32(")),
                    "{name}_f32"
                );
            }
        }
    }
}
