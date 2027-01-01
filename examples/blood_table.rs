//! Emit native reference bits for the first Blood modules. Inputs only are stored.
use ricemath_fftlog::{Complex, Error};
use std::io::{self, Write};

fn pair64(z: Complex<f64>) -> String {
    format!("{:016x},{:016x}", z.re.to_bits(), z.im.to_bits())
}

fn pair32(z: Complex<f32>) -> String {
    format!("{:08x},{:08x}", z.re.to_bits(), z.im.to_bits())
}

fn table(out: &mut impl Write) -> io::Result<()> {
    let values64 = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        -f64::MAX,
        1.0,
        -1.0,
    ];
    let values32 = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        f32::from_bits(1),
        -f32::from_bits(1),
        f32::MIN_POSITIVE,
        f32::MAX,
        -f32::MAX,
        1.0,
        -1.0,
    ];
    for re in values64 {
        for im in values64 {
            cases64(out, Complex::new(re, im), Complex::new(im, re))?;
        }
    }
    for re in values32 {
        for im in values32 {
            cases32(out, Complex::new(re, im), Complex::new(im, re))?;
        }
    }
    cases64(out, Complex::new(2.0, 3.0), Complex::new(4.0, 5.0))?;
    for (a, b) in [
        (Complex::new(2.0, 3.0), Complex::new(4.0, 5.0)),
        (
            Complex::new(16_777_216.0, 16_777_216.0),
            Complex::new(1.0, 1.0),
        ),
        (Complex::new(4097.0, 4096.0), Complex::new(4097.0, 4096.0)),
    ] {
        cases32(out, a, b)?;
    }
    for (name, reason) in [
        ("n", "must be positive"),
        ("", ""),
        ("mu", "must be finite"),
    ] {
        let error = Error::InvalidInput { name, reason };
        writeln!(out, "error_InvalidInput\t{name}\t{reason}\t{error}")?;
    }
    for (name, expected, found) in [("out", 8, 0), ("", 0, 0), ("scratch", usize::MAX, 1)] {
        let error = Error::Length {
            name,
            expected,
            found,
        };
        writeln!(out, "error_Length\t{name}\t{expected}\t{found}\t{error}")?;
    }
    for function in ["fht", "", "coefficients"] {
        let error = Error::Overflow { function };
        writeln!(out, "error_Overflow\t{function}\t{error}")?;
    }
    writeln!(out, "error_Write\t{}", Error::Write)
}

fn cases64(out: &mut impl Write, a: Complex<f64>, b: Complex<f64>) -> io::Result<()> {
    writeln!(
        out,
        "complex_new\t{}\t{}",
        pair64(a),
        pair64(Complex::new(a.re, a.im))
    )?;
    for (name, value) in [("add", a + b), ("sub", a - b), ("mul", a * b)] {
        writeln!(
            out,
            "complex_{name}\t{}\t{}\t{}",
            pair64(a),
            pair64(b),
            pair64(value)
        )?;
    }
    Ok(())
}

fn cases32(out: &mut impl Write, a: Complex<f32>, b: Complex<f32>) -> io::Result<()> {
    writeln!(
        out,
        "complex_new_f32\t{}\t{}",
        pair32(a),
        pair32(Complex::new(a.re, a.im))
    )?;
    for (name, value) in [("add", a + b), ("sub", a - b), ("mul", a * b)] {
        writeln!(
            out,
            "complex_{name}_f32\t{}\t{}\t{}",
            pair32(a),
            pair32(b),
            pair32(value)
        )?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    table(&mut io::stdout().lock())
}
