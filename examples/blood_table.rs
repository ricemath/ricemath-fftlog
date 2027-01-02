//! Emit native reference bits for the first Blood modules. Inputs only are stored.
use ricemath_fftlog::{Complex, Error, Float};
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
    grid_table(out)?;
    gamma_table(out)?;
    coefficient_table(out)?;
    batch_table(out)?;
    transform_table(out)?;
    mellin_table(out)?;
    uncertainty_table(out)?;
    writeln!(out, "error_Write\t{}", Error::Write)
}

fn list64(values: &[f64]) -> String {
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

fn list32(values: &[f32]) -> String {
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:08x}", v.to_bits()))
        .collect();
    parts.join(",")
}

/// Result text of a grid call: the bits, or `error ` and the text of the error.
/// The inputs of `fht_scratch_len`, as decimal numbers in the source; Rust gives the results.
const SCRATCH_INPUTS: [usize; 17] = [
    0,
    1,
    2,
    3,
    5,
    6,
    7,
    8,
    12,
    100,
    1000,
    1 << 62,
    (1 << 62) - 1,
    (1 << 62) + 1,
    1 << 63,
    (1 << 63) + 1,
    usize::MAX,
];

/// The lines of the public function `fht_scratch_len`.
fn transform_table(out: &mut impl Write) -> io::Result<()> {
    for n in SCRATCH_INPUTS {
        let text = ricemath_fftlog::fht_scratch_len(n)
            .map_or_else(|| "None".to_owned(), |v| v.to_string());
        writeln!(out, "fht_scratch_len\t{n}\t{text}")?;
    }
    Ok(())
}

/// Flat list of the parts of complex f64 values: re, im, re, im.
fn flat64(values: &[Complex<f64>]) -> String {
    let parts: Vec<f64> = values.iter().flat_map(|z| [z.re, z.im]).collect();
    list64(&parts)
}

/// Flat list of the parts of complex f32 values: re, im, re, im.
fn flat32(values: &[Complex<f32>]) -> String {
    let parts: Vec<f32> = values.iter().flat_map(|z| [z.re, z.im]).collect();
    list32(&parts)
}

/// The cases of `mellin` and `inverse_mellin`: the inputs only; Rust gives the results.
/// A case is the samples, `dln`, `c`, the length of `out` and the length of `scratch`.
type MellinCase = (&'static [f64], f64, f64, usize, usize);

/// 2^100: finite in f32, and its weight `exp(c u)` is not finite.
const BIG: f64 = f64::from_bits(0x4630_0000_0000_0000);

const MELLIN_CASES: [MellinCase; 12] = [
    (&[1.0, 2.0, 3.0, 4.0], 0.25, 0.5, 4, 4),
    (&[1.0, 2.0, 3.0], 0.5, 0.0, 3, 19),
    (&[0.5, 1.0, 2.0, 4.0, 1.0], 0.25, -0.5, 5, 37),
    (&[1.0, 2.0, 3.0, 4.0], 0.25, 0.5, 6, 9),
    (&[], 0.25, 0.5, 0, 0),
    (&[1.0, f64::NAN, 3.0, 4.0], 0.25, 0.5, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], 0.25, 0.5, 3, 4),
    (&[1.0, 2.0, 3.0, 4.0], 0.0, 0.5, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], 0.25, f64::INFINITY, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], 0.25, 0.5, 4, 3),
    (&[1.0, 2.0, 3.0, 4.0], 0.25, BIG, 4, 4),
    (&[BIG, 2.0, 3.0, 4.0], 0.25, 0.5, 4, 4),
];

fn mellin_table(out: &mut impl Write) -> io::Result<()> {
    for n in [0_usize, 1, 2, 3, 4, 5, 6, 7, usize::MAX] {
        let text = ricemath_fftlog::mellin_scratch_len(n)
            .map_or_else(|| "None".to_owned(), |v| v.to_string());
        writeln!(out, "mellin_scratch_len\t{n}\t{text}")?;
    }
    for (a, dln, c, out_len, scratch_len) in MELLIN_CASES {
        let mut data = vec![Complex::<f64>::ZERO; out_len];
        let mut work = vec![Complex::<f64>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::mellin(a, dln, c, &mut data, &mut work),
            |()| flat64(data.get(..a.len()).unwrap_or(&[])),
        );
        writeln!(
            out,
            "mellin\t{}\t{:016x}\t{:016x}\t{out_len}\t{scratch_len}\t{text}",
            list64(a),
            dln.to_bits(),
            c.to_bits()
        )?;
        let a32: Vec<f32> = a.iter().map(|v| f32::from_f64(*v)).collect();
        let (dln32, c32) = (f32::from_f64(dln), f32::from_f64(c));
        let mut data = vec![Complex::<f32>::ZERO; out_len];
        let mut work = vec![Complex::<f32>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::mellin(&a32, dln32, c32, &mut data, &mut work),
            |()| flat32(data.get(..a32.len()).unwrap_or(&[])),
        );
        writeln!(
            out,
            "mellin_f32\t{}\t{:08x}\t{:08x}\t{out_len}\t{scratch_len}\t{text}",
            list32(&a32),
            dln32.to_bits(),
            c32.to_bits()
        )?;
        // The inverse takes the same shapes: the samples become the real parts and the reverse the imaginary parts.
        let m: Vec<Complex<f64>> = a
            .iter()
            .rev()
            .zip(a)
            .map(|(im, re)| Complex::new(*re, *im))
            .collect();
        let mut back = vec![0.0_f64; out_len];
        let mut work = vec![Complex::<f64>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::inverse_mellin(&m, dln, c, &mut back, &mut work),
            |()| list64(back.get(..m.len()).unwrap_or(&[])),
        );
        writeln!(
            out,
            "inverse_mellin\t{}\t{:016x}\t{:016x}\t{out_len}\t{scratch_len}\t{text}",
            flat64(&m),
            dln.to_bits(),
            c.to_bits()
        )?;
        let m32: Vec<Complex<f32>> = m
            .iter()
            .map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im)))
            .collect();
        let mut back = vec![0.0_f32; out_len];
        let mut work = vec![Complex::<f32>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::inverse_mellin(&m32, dln32, c32, &mut back, &mut work),
            |()| list32(back.get(..m32.len()).unwrap_or(&[])),
        );
        writeln!(
            out,
            "inverse_mellin_f32\t{}\t{:08x}\t{:08x}\t{out_len}\t{scratch_len}\t{text}",
            flat32(&m32),
            dln32.to_bits(),
            c32.to_bits()
        )?;
    }
    Ok(())
}

fn grid_text<T>(result: Result<T, Error>, show: impl Fn(T) -> String) -> String {
    match result {
        Ok(value) => show(value),
        Err(error) => format!("error {error}"),
    }
}

/// The grid cases: the inputs only; Rust gives the results.
fn grid_table(out: &mut impl Write) -> io::Result<()> {
    grid_table_f64(out)?;
    grid_table_f32(out)?;
    grid_table_reciprocal32(out)
}

fn grid_table_f64(out: &mut impl Write) -> io::Result<()> {
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    let cases64: [(f64, f64, usize); 17] = [
        (2.0, 0.5, 3),
        (1.0, 0.1, 1),
        (1.0, 0.1, 8),
        (1.0e-3, 0.05, 64),
        (10.0, 1.0e-3, 17),
        (1.0, 1.0, 2),
        (3.5, 0.25, 5),
        (1.0e300, 100.0, 10),
        (1.0e-300, 100.0, 10),
        (1.0, 1.0e300, 3),
        (0.0, 0.5, 3),
        (-1.0, 0.5, 3),
        (nan, 0.5, 3),
        (inf, 0.5, 3),
        (2.0, 0.0, 3),
        (2.0, inf, 3),
        (2.0, 0.5, 0),
    ];
    for (center, dln, n) in cases64 {
        let mut grid = vec![0.0_f64; n];
        let text = grid_text(ricemath_fftlog::log_grid(center, dln, &mut grid), |()| {
            list64(&grid)
        });
        writeln!(
            out,
            "log_grid\t{:016x}\t{:016x}\t{n}\t{text}",
            center.to_bits(),
            dln.to_bits()
        )?;
    }
    Ok(())
}

fn grid_table_f32(out: &mut impl Write) -> io::Result<()> {
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    let cases32: [(f32, f32, usize); 11] = [
        (2.0, 0.5, 3),
        (1.0, 0.1, 8),
        (1.0e-3, 0.05, 64),
        (3.5, 0.25, 5),
        (1.0e30, 10.0, 9),
        (1.0e30, 100.0, 9),
        (0.0, 0.5, 3),
        (f32::NAN, 0.5, 3),
        (2.0, -1.0, 3),
        (2.0, f32::INFINITY, 3),
        (2.0, 0.5, 0),
    ];
    for (center, dln, n) in cases32 {
        let mut grid = vec![0.0_f32; n];
        let text = grid_text(ricemath_fftlog::log_grid(center, dln, &mut grid), |()| {
            list32(&grid)
        });
        writeln!(
            out,
            "log_grid_f32\t{:08x}\t{:08x}\t{n}\t{text}",
            center.to_bits(),
            dln.to_bits()
        )?;
    }
    let pairs64: [(f64, f64); 10] = [
        (2.0, 0.0),
        (1.0, 1.0),
        (3.0, -0.5),
        (1.0e-300, 700.0),
        (1.0e300, 800.0),
        (0.0, 0.0),
        (-2.0, 0.0),
        (2.0, nan),
        (2.0, inf),
        (nan, 1.0),
    ];
    for (center, offset) in pairs64 {
        let text = grid_text(ricemath_fftlog::reciprocal_center(center, offset), |v| {
            format!("{:016x}", v.to_bits())
        });
        writeln!(
            out,
            "reciprocal_center\t{:016x}\t{:016x}\t{text}",
            center.to_bits(),
            offset.to_bits()
        )?;
    }
    Ok(())
}

fn grid_table_reciprocal32(out: &mut impl Write) -> io::Result<()> {
    let pairs32: [(f32, f32); 8] = [
        (2.0, 0.0),
        (1.0, 1.0),
        (3.0, -0.5),
        (1.0e-30, 80.0),
        (1.0e30, 100.0),
        (0.0, 0.0),
        (2.0, f32::NAN),
        (f32::INFINITY, 1.0),
    ];
    for (center, offset) in pairs32 {
        let text = grid_text(ricemath_fftlog::reciprocal_center(center, offset), |v| {
            format!("{:08x}", v.to_bits())
        });
        writeln!(
            out,
            "reciprocal_center_f32\t{:08x}\t{:08x}\t{text}",
            center.to_bits(),
            offset.to_bits()
        )?;
    }
    Ok(())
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

/// Low 32 bits of a word.
fn low32(r: u64) -> u32 {
    u32::try_from(r & 0xffff_ffff).unwrap_or(0)
}

/// Next value of the fixed linear congruential sequence of the replay tables.
fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

/// Special values and thresholds of atan, atan2, hypot and log (f64), as bits.
fn atanlog_inputs64() -> Vec<u64> {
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
        0x3fe0_0000_0000_0000,
        0x4000_0000_0000_0000,
        0x3ff8_0000_0000_0000,
    ];
    for high in [
        0x4410_0000u64,
        0x3fdc_0000,
        0x3e40_0000,
        0x3fe6_0000,
        0x3ff3_0000,
        0x4003_8000,
        0x0010_0000,
        0x3fe6_a09e,
        0x3ff0_0000,
        0x7ff0_0000,
        0x6bb0_0000,
        0x1430_0000,
    ] {
        for word in [high - 1, high, high + 1] {
            for low in [0u64, 1, 0xffff_ffff] {
                let value = (word << 32) | low;
                bits.push(value);
                bits.push(value | (1 << 63));
            }
        }
    }
    let mut state: u64 = 0x1234_5678_9abc_def1;
    for k in 0..2400u64 {
        let r = lcg(&mut state);
        let exponent = if k % 4 == 3 {
            (r >> 40) & 0x7ff
        } else {
            0x380 + ((r >> 40) & 0x7ff) % 0x100
        };
        bits.push((r & 0x800f_ffff_ffff_ffff) | (exponent << 52));
    }
    bits
}

/// Special values and thresholds of atanf, atan2f and hypotf (f32), as bits.
fn atanlog_inputs32() -> Vec<u32> {
    let mut bits: Vec<u32> = vec![
        0,
        0x8000_0000,
        1,
        0x8000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0000,
        0xffc0_0001,
        0x3f80_0000,
        0xbf80_0000,
        0x3f00_0000,
        0x4000_0000,
        0x3fc0_0000,
    ];
    for word in [
        0x4c80_0000u32,
        0x3ee0_0000,
        0x3980_0000,
        0x0080_0000,
        0x3f30_0000,
        0x3f98_0000,
        0x401c_0000,
        0x5f80_0000,
        0x2080_0000,
        0x6c80_0000,
        0x1280_0000,
    ] {
        for delta in [-1i64, 0, 1] {
            let value = u32::try_from(i64::from(word) + delta).unwrap_or(0);
            bits.push(value);
            bits.push(value | 0x8000_0000);
        }
    }
    let mut state: u64 = 0x0fed_cba9_8765_4321;
    for k in 0..2400u32 {
        let r = lcg(&mut state);
        let exponent = if k % 4 == 3 {
            ((r >> 40) & 0xff) as u32
        } else {
            0x60 + (((r >> 40) & 0xff) as u32) % 0x40
        };
        bits.push((low32(r >> 8) & 0x807f_ffff) | (exponent << 23));
    }
    bits
}

/// Pairs (y, x) of f64 bits: all special pairs, then unequal magnitudes and scaling boundaries.
fn atanlog_pairs64() -> Vec<(u64, u64)> {
    let all = atanlog_inputs64();
    let specials = all.get(..17).unwrap_or(&[]);
    let mut pairs = Vec::new();
    for &y in specials {
        for &x in specials {
            pairs.push((y, x));
        }
    }
    let mut state: u64 = 0x7654_3210_fedc_ba98;
    for _ in 0..2400u32 {
        let r = lcg(&mut state);
        let ex = 0x300 + ((r >> 40) & 0x7ff) % 0x200;
        let delta = i64::from(u8::try_from((r >> 20) & 0xff).unwrap_or(0)) - 128;
        let ey =
            u64::try_from((i64::try_from(ex).unwrap_or(0) + delta).clamp(0, 0x7fe)).unwrap_or(0);
        let mx = r & 0x000f_ffff_ffff_ffff;
        let my = lcg(&mut state) & 0x000f_ffff_ffff_ffff;
        let sx = (r >> 63) << 63;
        let sy = (r >> 62 & 1) << 63;
        pairs.push(((my | (ey << 52) | sy), (mx | (ex << 52) | sx)));
    }
    // Scaling boundaries: exponents around 0x3ff + 510 and 0x3ff - 450, and the 64-step gap.
    for ex in [
        0x3ffu64 + 509,
        0x3ff + 510,
        0x3ff + 511,
        0x3ff - 451,
        0x3ff - 450,
        0x3ff - 449,
        0x7fe,
        1,
    ] {
        for gap in [0u64, 1, 63, 64, 65] {
            let ey = ex.saturating_sub(gap);
            pairs.push((
                ey << 52 | 0x0008_0000_0000_0001,
                ex << 52 | 0x000f_0000_0000_0003,
            ));
        }
    }
    pairs
}

/// Pairs (y, x) of f32 bits, as for f64.
fn atanlog_pairs32() -> Vec<(u32, u32)> {
    let all = atanlog_inputs32();
    let specials = all.get(..17).unwrap_or(&[]);
    let mut pairs = Vec::new();
    for &y in specials {
        for &x in specials {
            pairs.push((y, x));
        }
    }
    let mut state: u64 = 0x3141_5926_5358_9793;
    for _ in 0..2400u32 {
        let r = lcg(&mut state);
        let ex = 0x30 + (((r >> 40) & 0xff) as u32) % 0x90;
        let delta = i64::from(u8::try_from((r >> 20) & 0x3f).unwrap_or(0)) - 32;
        let ey = u32::try_from((i64::from(ex) + delta).clamp(0, 0xfe)).unwrap_or(0);
        let mx = low32(r) & 0x007f_ffff;
        let my = ((r >> 32) as u32) & 0x007f_ffff;
        let sx = ((r >> 63) as u32) << 31;
        let sy = (((r >> 62) & 1) as u32) << 31;
        pairs.push((my | (ey << 23) | sy, mx | (ex << 23) | sx));
    }
    for ex in [
        0x7fu32 + 59,
        0x7f + 60,
        0x7f + 61,
        0x7f - 61,
        0x7f - 60,
        0x7f - 59,
        0xfe,
        1,
    ] {
        for gap in [0u32, 1, 24, 25, 26, 27] {
            let ey = ex.saturating_sub(gap);
            pairs.push((ey << 23 | 0x0040_0001, ex << 23 | 0x0078_0003));
        }
    }
    pairs
}

fn atanlog_table(out: &mut impl Write) -> io::Result<()> {
    for bits in atanlog_inputs64() {
        let x = f64::from_bits(bits);
        writeln!(out, "atan\t{bits:016x}\t{:016x}", libm::atan(x).to_bits())?;
        writeln!(out, "log\t{bits:016x}\t{:016x}", libm::log(x).to_bits())?;
    }
    for bits in atanlog_inputs32() {
        let x = f32::from_bits(bits);
        writeln!(out, "atanf\t{bits:08x}\t{:08x}", libm::atanf(x).to_bits())?;
    }
    for (yb, xb) in atanlog_pairs64() {
        let (y, x) = (f64::from_bits(yb), f64::from_bits(xb));
        writeln!(
            out,
            "atan2\t{yb:016x}\t{xb:016x}\t{:016x}",
            libm::atan2(y, x).to_bits()
        )?;
        writeln!(
            out,
            "hypot\t{yb:016x}\t{xb:016x}\t{:016x}",
            libm::hypot(y, x).to_bits()
        )?;
    }
    for (yb, xb) in atanlog_pairs32() {
        let (y, x) = (f32::from_bits(yb), f32::from_bits(xb));
        writeln!(
            out,
            "atan2f\t{yb:08x}\t{xb:08x}\t{:08x}",
            libm::atan2f(y, x).to_bits()
        )?;
        writeln!(
            out,
            "hypotf\t{yb:08x}\t{xb:08x}\t{:08x}",
            libm::hypotf(y, x).to_bits()
        )?;
    }
    Ok(())
}

/// Special values, thresholds and the overflow and underflow boundaries of exp, expm1, `expo2`,
/// `k_expo2` and cosh (f64), as bits.
fn exp_inputs() -> Vec<u64> {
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
        // 709.782712893383973096, -708.39641853226410622, -745.13321910194110842 and neighbours
        0x4086_2e42_fefa_39ef,
        0x4086_2e42_fefa_39ee,
        0x4086_2e42_fefa_39f0,
        0xc086_232b_dd7a_bcd2,
        0xc086_232b_dd7a_bcd1,
        0xc086_232b_dd7a_bcd3,
        0xc087_4910_d52d_3051,
        0xc087_4910_d52d_3052,
        0xc087_4910_d52d_3050,
    ];
    for high in [
        0x4086_232bu64,
        0x3fd6_2e42,
        0x3ff0_a2b2,
        0x3e30_0000,
        0x4043_687a,
        0x3c90_0000,
        0x3fe6_2e42,
        0x4086_2e42,
        0x0010_0000,
        0x7ff0_0000,
    ] {
        for word in [high - 1, high, high + 1] {
            for low in [0u64, 1, 0xffff_ffff] {
                let value = (word << 32) | low;
                bits.push(value);
                bits.push(value | (1 << 63));
            }
        }
    }
    let mut state: u64 = 0x5851_f42d_4c95_7f2d;
    for k in 0..2400u64 {
        let r = lcg(&mut state);
        let exponent = if k % 8 == 7 {
            (r >> 40) & 0x7ff
        } else {
            0x3c0 + ((r >> 40) & 0x7ff) % 0x50
        };
        bits.push((r & 0x800f_ffff_ffff_ffff) | (exponent << 52));
    }
    bits
}

/// Plain-source reference of the private `expo2` and `k_expo2` of libm: exp(x - 2043 ln2) * 2^1021 * 2^1021.
fn expo2_reference(x: f64) -> f64 {
    let kln2 = f64::from_bits(0x4096_2066_151a_dd8b);
    let scale = f64::from_bits(0x7fc0_0000_0000_0000);
    libm::exp(x - kln2) * scale * scale
}

fn exp_table(out: &mut impl Write) -> io::Result<()> {
    for bits in exp_inputs() {
        let x = f64::from_bits(bits);
        for (name, value) in [
            ("exp", libm::exp(x)),
            ("expm1", libm::expm1(x)),
            ("cosh", libm::cosh(x)),
            ("expo2", expo2_reference(x)),
            ("k_expo2", expo2_reference(x)),
        ] {
            writeln!(out, "{name}\t{bits:016x}\t{:016x}", value.to_bits())?;
        }
    }
    Ok(())
}

/// All Bessel branch thresholds from libm 0.2.16 j0.rs and j1.rs.
fn bessel_inputs() -> Vec<u64> {
    let mut bits = vec![
        0,
        1 << 63,
        1,
        (1 << 63) | 1,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0xfff8_0000_0000_0001,
    ];
    for high in [
        0x3800_0000u64,
        0x3f20_0000,
        0x4000_0000,
        0x4800_0000,
        0x7fe0_0000,
        0x7ff0_0000,
        0x3e40_0000,
        0x3c90_0000,
        0x4020_0000,
        0x4012_2e8b,
        0x4006_db6d,
    ] {
        for word in [high - 1, high, high + 1] {
            for low in [0u64, 1, 0xffff_ffff] {
                let value = (word << 32) | low;
                bits.extend([value, value | (1 << 63)]);
            }
        }
    }
    // Fixed sequence across the finite exponent range, plus a dense moderate range.
    let mut state = 0x1234_5678_9abc_def1;
    for k in 0..2400u64 {
        let r = lcg(&mut state);
        let exponent = if k % 2 == 0 {
            (r >> 40) % 0x7ff
        } else {
            0x3f0 + (r >> 40) % 0x30
        };
        bits.push((r & 0x800f_ffff_ffff_ffff) | (exponent << 52));
    }
    bits
}

fn bessel_table(out: &mut impl Write) -> io::Result<()> {
    for bits in bessel_inputs() {
        let x = f64::from_bits(bits);
        for (name, value) in [
            ("j0", libm::j0(x)),
            ("y0", libm::y0(x)),
            ("j1", libm::j1(x)),
            ("y1", libm::y1(x)),
        ] {
            writeln!(out, "{name}\t{bits:016x}\t{:016x}", value.to_bits())?;
        }
    }
    Ok(())
}

/// Remaining ports: explicit special values, adjacent threshold words and a fixed sequence.
fn remaining_inputs64() -> Vec<u64> {
    let mut bits = vec![
        0,
        1 << 63,
        1,
        (1 << 63) | 1,
        0x000f_ffff_ffff_ffff,
        0x800f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0xfff8_0000_0000_0001,
    ];
    for high in [
        0x3e10_0000u64,
        0x52d0_0000,
        0x4086_2e42,
        0x3ff0_0000,
        0x3e50_0000,
        0x3fe1_93ea,
        0x4034_0000,
        0x3fd0_58ae,
        0x0010_0000,
    ] {
        for word in [high - 1, high, high + 1] {
            for low in [0u64, 1, 0xffff_ffff] {
                for sign in [0, 1 << 63] {
                    bits.push((word << 32) | low | sign);
                }
            }
        }
    }
    let mut state = 0x72a4_159b_24ef_3601;
    for k in 0..2400 {
        let r = lcg(&mut state);
        let exponent = if k % 4 == 3 {
            (r >> 40) & 0x7ff
        } else {
            0x3d0 + ((r >> 40) & 0x7ff) % 0x40
        };
        bits.push((r & 0x800f_ffff_ffff_ffff) | (exponent << 52));
    }
    bits
}

fn remaining_inputs32() -> Vec<u32> {
    let mut bits = vec![
        0,
        0x8000_0000,
        1,
        0x8000_0001,
        0x007f_ffff,
        0x807f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0000,
        0xffc0_0001,
    ];
    for word in [0x0080_0000u32, 0x7f80_0000, 0x3f80_0000, 0x3f35_04f3] {
        for value in [word - 1, word, word + 1] {
            bits.push(value);
            bits.push(value | 0x8000_0000);
        }
    }
    let mut state = 0x1b42_839a_f65c_7201;
    for _ in 0..2400 {
        bits.push(low32(lcg(&mut state)));
    }
    bits
}

fn remaining_table(out: &mut impl Write) -> io::Result<()> {
    for bits in remaining_inputs64() {
        let x = f64::from_bits(bits);
        for (name, value) in [("sinh", libm::sinh(x)), ("tanh", libm::tanh(x))] {
            writeln!(out, "{name}\t0\t{bits:016x}\t{:016x}", value.to_bits())?;
        }
        // Cycle signed orders independently of exponent. Each pair is deterministic.
        let n = i32::try_from(bits % 129).unwrap_or(0) - 64;
        writeln!(
            out,
            "jn\t{n}\t{bits:016x}\t{:016x}",
            libm::jn(n, x).to_bits()
        )?;
    }
    // Forward and backward recurrence at n-1, n and n+1, both normalizations,
    // rescaling, Taylor underflow, signed order symmetry and all four asymptotic phases.
    for n in [
        -1000i32, -256, -150, -34, -33, -32, -3, -2, -1, 0, 1, 2, 3, 4, 5, 32, 33, 34, 150, 256,
        1000,
    ] {
        for x in [
            0.0,
            -0.0,
            f64::from_bits(1),
            -f64::from_bits(1),
            f64::from_bits(0x3e10_0000_0000_0000),
            0.5,
            1.0,
            2.5,
            f64::from(n.abs()) - 1.0,
            f64::from(n.abs()),
            f64::from(n.abs()) + 1.0,
            f64::from_bits(0x52d0_0000_0000_0000),
        ] {
            for x in [x, -x] {
                let bits = x.to_bits();
                writeln!(
                    out,
                    "jn\t{n}\t{bits:016x}\t{:016x}",
                    libm::jn(n, x).to_bits()
                )?;
            }
        }
    }
    for n in [i32::MIN, i32::MAX] {
        for bits in [
            0u64,
            1,
            1 << 63,
            (1 << 63) | 1,
            0x7ff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
        ] {
            writeln!(
                out,
                "jn\t{n}\t{bits:016x}\t{:016x}",
                libm::jn(n, f64::from_bits(bits)).to_bits()
            )?;
        }
    }
    for bits in remaining_inputs32() {
        writeln!(
            out,
            "logf\t0\t{bits:08x}\t{:08x}",
            libm::logf(f32::from_bits(bits)).to_bits()
        )?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    // The argument `trig` selects the trigonometric table; the default table is unchanged.
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("remaining") {
        remaining_table(&mut out)
    } else if argument.as_deref() == Some("bessel") {
        bessel_table(&mut out)
    } else if argument.as_deref() == Some("trig") {
        trig_table(&mut out)
    } else if argument.as_deref() == Some("atanlog") {
        atanlog_table(&mut out)
    } else if argument.as_deref() == Some("exp") {
        exp_table(&mut out)
    } else {
        table(&mut out)
    }
}

/// The inputs of `ln_gamma`: points of the fixture file, the edges of the range and each error case.
const GAMMA_CASES: [(f64, f64); 20] = [
    (0.25, 0.0),
    (0.25, 0.125),
    (0.5, -0.5),
    (1.0, 0.0),
    (1.0, 3.5),
    (1.5, -12.0),
    (2.75, 1.0),
    (6.0, 50.0),
    (9.5, 0.0),
    (40.0, 0.125),
    (1024.0, 700.0),
    (5.0, 0.0),
    (1.0e6, 1.0e6),
    (1.0e-300, -1.0e6),
    (0.0, 1.0),
    (-1.0, 0.0),
    (1.0e6 + 1.0, 0.0),
    (1.0, -1.0e6 - 1.0),
    (f64::NAN, 0.0),
    (1.0, f64::INFINITY),
];

/// The inputs of `ln_gamma_f32`.
const GAMMA_CASES32: [(f32, f32); 12] = [
    (0.25, 0.0),
    (0.5, -0.5),
    (1.0, 3.5),
    (2.75, 1.0),
    (6.0, 50.0),
    (40.0, 0.125),
    (5.0, 0.0),
    (1.0e6, 1.0e6),
    (0.0, 1.0),
    (-1.0, 0.0),
    (f32::NAN, 0.0),
    (1.0, f32::INFINITY),
];

/// The lines of the public functions `ln_gamma` and `ln_gamma_f32`.
fn gamma_table(out: &mut impl Write) -> io::Result<()> {
    for (re, im) in GAMMA_CASES {
        let text = grid_text(ricemath_fftlog::ln_gamma(Complex::new(re, im)), pair64);
        writeln!(
            out,
            "ln_gamma\t{:016x}\t{:016x}\t{text}",
            re.to_bits(),
            im.to_bits()
        )?;
    }
    for (re, im) in GAMMA_CASES32 {
        let text = grid_text(ricemath_fftlog::ln_gamma(Complex::new(re, im)), pair32);
        writeln!(
            out,
            "ln_gamma_f32\t{:08x}\t{:08x}\t{text}",
            re.to_bits(),
            im.to_bits()
        )?;
    }
    Ok(())
}

/// The inputs of `coefficients`: (mu, bias, n, dln, offset, out length).
const COEFFICIENT_CASES: [(f64, f64, usize, f64, f64, usize); 25] = [
    (0.0, 0.0, 8, 0.25, 0.0, 5),
    (0.0, 0.0, 8, 0.25, 0.5, 5),
    (0.0, 0.0, 9, 0.125, 0.0, 5),
    (0.0, 0.25, 8, 0.25, 0.5, 5),
    (0.5, 0.0, 16, 0.2, 0.3, 9),
    (2.0, -0.25, 9, 0.125, 0.0, 6),
    (1.0, 0.0, 1, 0.25, 0.0, 1),
    (f64::NAN, 0.0, 8, 0.2, 0.0, 5),
    (f64::INFINITY, 0.0, 8, 0.2, 0.0, 5),
    (0.0, f64::NAN, 8, 0.2, 0.0, 5),
    (0.0, 1.0, 8, 0.2, 0.0, 5),
    (0.0, -1.0, 8, 0.2, 0.0, 5),
    (-1.0, 0.0, 8, 0.2, 0.0, 5),
    (0.0, 0.0, 0, 0.2, 0.0, 5),
    (0.0, 0.0, 8, 0.0, 0.0, 5),
    (0.0, 0.0, 8, -0.2, 0.0, 5),
    (0.0, 0.0, 8, f64::NAN, 0.0, 5),
    (0.0, 0.0, 8, f64::INFINITY, 0.0, 5),
    (0.0, 0.0, 8, f64::MIN_POSITIVE, 0.0, 5),
    (0.0, 0.0, 8, 0.2, f64::NAN, 5),
    (0.0, 0.0, 8, 0.2, f64::MAX, 5),
    (0.0, 0.0, 8, 0.2, 0.0, 4),
    (0.0, 0.0, usize::MAX, 0.2, 0.0, 0),
    (1000.0, 900.0, 1, 0.25, 0.0, 1),
    (0.0, 0.0, 3, 0.5, 0.0, 2),
];

/// The inputs of `coefficients_f32`.
const COEFFICIENT_CASES32: [(f32, f32, usize, f32, f32, usize); 12] = [
    (0.0, 0.0, 8, 0.25, 0.0, 5),
    (0.0, 0.0, 8, 0.25, 0.5, 5),
    (0.5, 0.25, 9, 0.125, 0.3, 5),
    (2.0, -0.25, 16, 0.2, 0.0, 9),
    (f32::NAN, 0.0, 8, 0.2, 0.0, 5),
    (0.0, 1.0, 8, 0.2, 0.0, 5),
    (0.0, 0.0, 0, 0.2, 0.0, 5),
    (0.0, 0.0, 8, 0.0, 0.0, 5),
    (0.0, 0.0, 8, 0.2, f32::NAN, 5),
    (0.0, 0.0, 8, 0.2, 0.0, 4),
    (100.0, 50.0, 1, 0.25, 0.0, 1),
    (0.0, 0.0, 3, 0.5, 0.0, 2),
];

/// The inputs of `low_ringing_offset`: (mu, bias, dln, initial).
const OFFSET_CASES: [(f64, f64, f64, f64); 14] = [
    (0.0, 0.0, 0.25, 0.0),
    (0.0, 0.0, 0.125, 0.0),
    (0.5, 0.25, 0.25, 0.0),
    (2.0, -0.25, 0.125, 0.0),
    (0.0, 0.0, 0.25, 0.3),
    (f64::NAN, 0.0, 0.2, 0.0),
    (0.0, 1.0, 0.2, 0.0),
    (-1.0, 0.0, 0.2, 0.0),
    (0.0, 0.0, 0.0, 0.0),
    (0.0, 0.0, f64::NAN, 0.0),
    (0.0, 0.0, f64::MIN_POSITIVE, 0.0),
    (0.0, 0.0, 0.2, f64::NAN),
    (0.0, 0.0, 0.2, f64::MAX),
    (0.0, 0.0, 1.0e-3, 1.0),
];

/// The inputs of `low_ringing_offset_f32`.
const OFFSET_CASES32: [(f32, f32, f32, f32); 8] = [
    (0.0, 0.0, 0.25, 0.0),
    (0.5, 0.25, 0.25, 0.0),
    (2.0, -0.25, 0.125, 0.3),
    (f32::NAN, 0.0, 0.2, 0.0),
    (0.0, 1.0, 0.2, 0.0),
    (0.0, 0.0, 0.0, 0.0),
    (0.0, 0.0, 0.2, f32::NAN),
    (0.0, 0.0, 0.2, f32::MAX),
];

/// The lines of the public functions of the module `coefficient`.
fn coefficient_table(out: &mut impl Write) -> io::Result<()> {
    for (mu, bias, n, dln, offset, len) in COEFFICIENT_CASES {
        let mut buffer = vec![Complex::ZERO; len];
        let result = ricemath_fftlog::coefficients(mu, bias, n, dln, offset, &mut buffer);
        let shown = match result {
            Ok(()) => {
                let flat: Vec<f64> = buffer
                    .iter()
                    .take(n / 2 + 1)
                    .flat_map(|z| [z.re, z.im])
                    .collect();
                list64(&flat)
            }
            Err(error) => format!("error {error}"),
        };
        writeln!(
            out,
            "coefficients\t{:016x}\t{:016x}\t{n}\t{:016x}\t{:016x}\t{len}\t{shown}",
            mu.to_bits(),
            bias.to_bits(),
            dln.to_bits(),
            offset.to_bits()
        )?;
    }
    for (mu, bias, n, dln, offset, len) in COEFFICIENT_CASES32 {
        let mut buffer = vec![Complex::ZERO; len];
        let result = ricemath_fftlog::coefficients(mu, bias, n, dln, offset, &mut buffer);
        let shown = match result {
            Ok(()) => {
                let flat: Vec<f32> = buffer
                    .iter()
                    .take(n / 2 + 1)
                    .flat_map(|z| [z.re, z.im])
                    .collect();
                list32(&flat)
            }
            Err(error) => format!("error {error}"),
        };
        writeln!(
            out,
            "coefficients_f32\t{:08x}\t{:08x}\t{n}\t{:08x}\t{:08x}\t{len}\t{shown}",
            mu.to_bits(),
            bias.to_bits(),
            dln.to_bits(),
            offset.to_bits()
        )?;
    }
    for (mu, bias, dln, initial) in OFFSET_CASES {
        let shown = grid_text(
            ricemath_fftlog::low_ringing_offset(mu, bias, dln, initial),
            |v: f64| format!("{:016x}", v.to_bits()),
        );
        writeln!(
            out,
            "low_ringing_offset\t{:016x}\t{:016x}\t{:016x}\t{:016x}\t{shown}",
            mu.to_bits(),
            bias.to_bits(),
            dln.to_bits(),
            initial.to_bits()
        )?;
    }
    for (mu, bias, dln, initial) in OFFSET_CASES32 {
        let shown = grid_text(
            ricemath_fftlog::low_ringing_offset(mu, bias, dln, initial),
            |v: f32| format!("{:08x}", v.to_bits()),
        );
        writeln!(
            out,
            "low_ringing_offset_f32\t{:08x}\t{:08x}\t{:08x}\t{:08x}\t{shown}",
            mu.to_bits(),
            bias.to_bits(),
            dln.to_bits(),
            initial.to_bits()
        )?;
    }
    Ok(())
}

/// The inputs of one row group of `low_ringing_offset_batch`.
type OffsetCase<'a> = (&'a [f64], &'a [f64], &'a [f64], &'a [f64], usize);

/// The text of the first fault of a batch: `none`, or the row and the error.
fn fault_text(fault: &ricemath_fftlog::batch::RowFault) -> String {
    match fault {
        None => "none".to_string(),
        Some((index, error)) => format!("{index}:{error}"),
    }
}

/// The lines of the batch functions. Each result is `first list;second list;fault`.
fn batch_table(out: &mut impl Write) -> io::Result<()> {
    let ln_gamma_cases: [(&[f64], &[f64], usize, usize); 6] = [
        (&[1.0, 5.0, 0.25], &[0.0, 0.0, 0.125], 3, 3),
        (&[2.75, 9.5], &[1.0, 0.0], 2, 2),
        (&[1.0, 0.0, 6.0, -1.0], &[0.5, 1.0, 50.0, 0.0], 4, 4),
        (&[1.0, 2.0], &[0.0], 2, 2),
        (&[1.0, 2.0], &[0.0, 0.0], 1, 2),
        (&[1.0, 2.0], &[0.0, 0.0], 2, 3),
    ];
    for (re, im, len_re, len_im) in ln_gamma_cases {
        let mut out_re = vec![0.0; len_re];
        let mut out_im = vec![0.0; len_im];
        let shown = match ricemath_fftlog::batch::ln_gamma_batch(re, im, &mut out_re, &mut out_im) {
            Ok(fault) => format!(
                "{};{};{}",
                list64(&out_re),
                list64(&out_im),
                fault_text(&fault)
            ),
            Err(error) => format!("error {error}"),
        };
        writeln!(
            out,
            "ln_gamma_batch\t{}\t{}\t{len_re}\t{len_im}\t{shown}",
            list64(re),
            list64(im)
        )?;
    }
    let center_cases: [(&[f64], &[f64], usize); 5] = [
        (&[1.0, 2.0, 0.5], &[0.0, 0.5, -1.0], 3),
        (&[1.0, -1.0, 2.0], &[0.0, 0.0, f64::NAN], 3),
        (&[4.0], &[800.0], 1),
        (&[1.0, 2.0], &[0.0], 2),
        (&[1.0, 2.0], &[0.0, 0.0], 3),
    ];
    for (center, offset, len) in center_cases {
        let mut buffer = vec![0.0; len];
        let shown =
            match ricemath_fftlog::batch::reciprocal_center_batch(center, offset, &mut buffer) {
                Ok(fault) => format!("{};{}", list64(&buffer), fault_text(&fault)),
                Err(error) => format!("error {error}"),
            };
        writeln!(
            out,
            "reciprocal_center_batch\t{}\t{}\t{len}\t{shown}",
            list64(center),
            list64(offset)
        )?;
    }
    offset_batch_table(out)
}

/// The lines of `low_ringing_offset_batch`.
fn offset_batch_table(out: &mut impl Write) -> io::Result<()> {
    let offset_cases: [OffsetCase<'_>; 6] = [
        (&[0.0, 0.5], &[0.0, 0.25], &[0.25, 0.25], &[0.0, 0.0], 2),
        (&[2.0], &[-0.25], &[0.125], &[0.3], 1),
        (
            &[0.0, f64::NAN, 0.0],
            &[0.0, 0.0, 1.0],
            &[0.25, 0.25, 0.25],
            &[0.0, 0.0, 0.0],
            3,
        ),
        (&[0.0, 0.0], &[0.0], &[0.25, 0.25], &[0.0, 0.0], 2),
        (&[0.0, 0.0], &[0.0, 0.0], &[0.25], &[0.0, 0.0], 2),
        (&[0.0, 0.0], &[0.0, 0.0], &[0.25, 0.25], &[0.0, 0.0], 1),
    ];
    for (mu, bias, dln, initial, len) in offset_cases {
        let mut buffer = vec![0.0; len];
        let shown = match ricemath_fftlog::batch::low_ringing_offset_batch(
            mu,
            bias,
            dln,
            initial,
            &mut buffer,
        ) {
            Ok(fault) => format!("{};{}", list64(&buffer), fault_text(&fault)),
            Err(error) => format!("error {error}"),
        };
        writeln!(
            out,
            "low_ringing_offset_batch\t{}\t{}\t{}\t{}\t{len}\t{shown}",
            list64(mu),
            list64(bias),
            list64(dln),
            list64(initial)
        )?;
    }
    Ok(())
}

/// A case of `mellin_u`: samples, `std_dev`, `dln`, `c`, and the lengths of `out`, `out_var` and `scratch`.
type UncertaintyCase = (
    &'static [f64],
    &'static [f64],
    f64,
    f64,
    usize,
    usize,
    usize,
);

const UNCERTAINTY_CASES: [UncertaintyCase; 12] = [
    (&[1.0, 2.0, 3.0, 4.0], &[0.1], 0.25, 0.5, 4, 4, 4),
    (&[1.0, 2.0, 3.0], &[0.1, 0.2, 0.3], 0.5, 0.0, 3, 3, 19),
    (&[0.5, 1.0, 2.0, 4.0, 1.0], &[0.0], 0.25, -0.5, 5, 5, 37),
    (&[1.0, 2.0, 3.0, 4.0], &[0.1, 0.2], 0.25, 0.5, 4, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[-0.1], 0.25, 0.5, 4, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[f64::NAN], 0.25, 0.5, 4, 4, 4),
    (&[], &[0.1], 0.25, 0.5, 0, 0, 0),
    (&[1.0, f64::NAN, 3.0, 4.0], &[0.1], 0.25, 0.5, 4, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[0.1], 0.25, 0.5, 4, 3, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[0.1], 0.25, 0.5, 3, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[0.1], 0.0, 0.5, 4, 4, 4),
    (&[1.0, 2.0, 3.0, 4.0], &[0.1], 0.25, BIG, 4, 4, 4),
];

/// The cases of `amplitude_phase_std`: re, im, `var_re`, `var_im`, cov.
const AMPLITUDE_CASES: [[f64; 5]; 9] = [
    [3.0, 4.0, 0.01, 0.02, 0.005],
    [1.0, 0.0, 0.1, 0.1, 0.0],
    [-2.0, 1.5, 0.04, 0.09, -0.01],
    [0.0, 0.0, 0.1, 0.1, 0.0],
    [1.0, 1.0, 1.0, 1.0, 0.0],
    [f64::NAN, 1.0, 0.1, 0.1, 0.0],
    [1.0, 1.0, -0.1, 0.1, 0.0],
    [1.0, 1.0, 0.1, f64::INFINITY, 0.0],
    [1.0, 1.0, 0.1, 0.1, 5.0],
];

/// The lines of the public functions of the module `uncertainty`.
fn uncertainty_table(out: &mut impl Write) -> io::Result<()> {
    for n in [
        0_usize,
        1,
        2,
        3,
        4,
        5,
        8,
        100,
        usize::MAX / 2,
        usize::MAX / 2 + 1,
        usize::MAX,
    ] {
        let text = ricemath_fftlog::fht_u_scratch_len(n)
            .map_or_else(|| "None".to_owned(), |v| v.to_string());
        writeln!(out, "fht_u_scratch_len\t{n}\t{text}")?;
    }
    for [re, im, vr, vi, cov] in AMPLITUDE_CASES {
        let text = grid_text(
            ricemath_fftlog::amplitude_phase_std(re, im, vr, vi, cov),
            |(a, p)| list64(&[a, p]),
        );
        writeln!(
            out,
            "amplitude_phase_std\t{:016x}\t{:016x}\t{:016x}\t{:016x}\t{:016x}\t{text}",
            re.to_bits(),
            im.to_bits(),
            vr.to_bits(),
            vi.to_bits(),
            cov.to_bits()
        )?;
        let [re, im, vr, vi, cov] = [re, im, vr, vi, cov].map(f32::from_f64);
        let text = grid_text(
            ricemath_fftlog::amplitude_phase_std(re, im, vr, vi, cov),
            |(a, p)| list32(&[a, p]),
        );
        writeln!(
            out,
            "amplitude_phase_std_f32\t{:08x}\t{:08x}\t{:08x}\t{:08x}\t{:08x}\t{text}",
            re.to_bits(),
            im.to_bits(),
            vr.to_bits(),
            vi.to_bits(),
            cov.to_bits()
        )?;
    }
    mellin_u_table(out)
}

/// The lines of `mellin_u` and `mellin_u_f32`.
fn mellin_u_table(out: &mut impl Write) -> io::Result<()> {
    for (a, sigma, dln, c, out_len, var_len, scratch_len) in UNCERTAINTY_CASES {
        let mut data = vec![Complex::<f64>::ZERO; out_len];
        let mut var = vec![[0.0_f64; 3]; var_len];
        let mut work = vec![Complex::<f64>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::mellin_u(a, sigma, dln, c, &mut data, &mut var, &mut work),
            |()| {
                let flat: Vec<f64> = var.iter().take(a.len()).flatten().copied().collect();
                format!(
                    "{};{}",
                    flat64(data.get(..a.len()).unwrap_or(&[])),
                    list64(&flat)
                )
            },
        );
        writeln!(
            out,
            "mellin_u\t{}\t{}\t{:016x}\t{:016x}\t{out_len}\t{var_len}\t{scratch_len}\t{text}",
            list64(a),
            list64(sigma),
            dln.to_bits(),
            c.to_bits()
        )?;
        let a32: Vec<f32> = a.iter().map(|v| f32::from_f64(*v)).collect();
        let s32: Vec<f32> = sigma.iter().map(|v| f32::from_f64(*v)).collect();
        let (dln32, c32) = (f32::from_f64(dln), f32::from_f64(c));
        let mut data = vec![Complex::<f32>::ZERO; out_len];
        let mut var = vec![[0.0_f32; 3]; var_len];
        let mut work = vec![Complex::<f32>::ZERO; scratch_len];
        let text = grid_text(
            ricemath_fftlog::mellin_u(&a32, &s32, dln32, c32, &mut data, &mut var, &mut work),
            |()| {
                let flat: Vec<f32> = var.iter().take(a32.len()).flatten().copied().collect();
                format!(
                    "{};{}",
                    flat32(data.get(..a32.len()).unwrap_or(&[])),
                    list32(&flat)
                )
            },
        );
        writeln!(
            out,
            "mellin_u_f32\t{}\t{}\t{:08x}\t{:08x}\t{out_len}\t{var_len}\t{scratch_len}\t{text}",
            list32(&a32),
            list32(&s32),
            dln32.to_bits(),
            c32.to_bits()
        )?;
    }
    Ok(())
}
