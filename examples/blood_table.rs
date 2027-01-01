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

/// Inputs of the trigonometric replay: a fixed sequence, the same on every run.
fn trig_inputs() -> Vec<u64> {
    let mut bits: Vec<u64> = vec![
        0x0000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x0000_0000_0000_0001,
        0x8000_0000_0000_0001,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0xfff8_0000_0000_0001,
        0x3ff0_0000_0000_0000,
        0xbff0_0000_0000_0000,
    ];
    // Each threshold on the high word of |x|, with low words 0, 1 and all ones, both signs.
    for high in [
        0x3e46_a09eu64,
        0x3e50_0000,
        0x3fe9_21fb,
        0x4002_d97c,
        0x400f_6a7a,
        0x4012_d97c,
        0x4015_fdbc,
        0x4019_21fb,
        0x401c_463b,
        0x4139_21fb,
        0x7ff0_0000,
        0x0010_0000,
    ] {
        for word in [high - 1, high, high + 1] {
            for low in [0u64, 1, 0xffff_ffff] {
                let value = (word << 32) | low;
                bits.push(value);
                bits.push(value | (1 << 63));
            }
        }
    }
    // Neighbours of multiples of pi/2, small and large.
    let large = [
        1_000.0,
        65_536.0,
        1_000_000.0,
        1_073_741_824.0,
        1_099_511_627_776.0,
        4_503_599_627_370_496.0,
    ];
    for k in (1..=240u32).map(f64::from).chain(large) {
        let base = (k * core::f64::consts::FRAC_PI_2).to_bits();
        for step in 0..5u64 {
            let value = base + step - 2;
            bits.push(value);
            bits.push(value | (1 << 63));
        }
    }
    // Fixed linear congruential sequence: mostly moderate exponents, every eighth any exponent.
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for k in 0..2400u64 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let selector = (state >> 40) & 0xfff;
        let exponent = if k % 8 == 7 {
            selector & 0x7ff
        } else {
            0x3c0 + selector % 0x90
        };
        bits.push((state & 0x800f_ffff_ffff_ffff) | (exponent << 52));
    }
    bits
}

fn trig_table(out: &mut impl Write) -> io::Result<()> {
    for bits in trig_inputs() {
        let x = f64::from_bits(bits);
        writeln!(
            out,
            "trig_sin\t{bits:016x}\t{:016x}",
            libm::sin(x).to_bits()
        )?;
        writeln!(
            out,
            "trig_cos\t{bits:016x}\t{:016x}",
            libm::cos(x).to_bits()
        )?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    // The argument `trig` selects the trigonometric table; the default table is unchanged.
    if std::env::args().nth(1).as_deref() == Some("trig") {
        trig_table(&mut out)
    } else {
        table(&mut out)
    }
}
