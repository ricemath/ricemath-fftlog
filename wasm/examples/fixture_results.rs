//! Prints the result of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-fftlog-wasm --example fixture_results`
//!
//! Format of the output. Fields are separated by tabs. Each fixture row gives one line:
//!
//! `R`, type, function number, name, arguments, results, status, detail
//!
//! - type: `f64`, `f32`, or `text` (a function with text or integers only). Every row here is `f64`.
//! - function number: the position of the function name in the sorted list of the names in the
//!   fixture file, from 0.
//! - name: the function name, then `:` and the line number of the fixture row in the file
//!   (the first line of the file is line 1).
//! - arguments and results: lists separated by commas. A floating-point number is its bits as 16
//!   (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t`
//!   and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers (real, imaginary).
//!   A slice argument is `n` and its length, then its elements. An empty list is `-`.
//! - status: the C status number. 0 is success.
//! - detail: the name of the detail field that the C function sets, or `-`.
//!
//! The last line is `END`, a tab, and the number of `R` lines. The program ends with a failure
//! status when a result does not agree with the fixture value at the tolerance of the Rust tests.

use core::str::FromStr;
use ricemath_fftlog::{
    Complex, Error, coefficients, fht, fht_scratch_len, ln_gamma, low_ringing_offset,
};
use std::io::Write as _;
use std::process::ExitCode;

/// The fixture file.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Fixture rows that no public Rust function can run: the exact `name:line` and the reason.
/// Every row is runnable, so the list is empty.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

/// The values that a row gives: the printed result and the values that the fixture checks.
type Values = (Vec<f64>, Vec<f64>);

/// One computed row.
struct Computed {
    /// The arguments as text items.
    args: Vec<String>,
    /// The values, or the library error.
    outcome: Result<Values, Error>,
    /// The tolerance.
    limit: f64,
}

/// The bits of a number.
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

/// A slice argument: its length, then its elements.
fn slice_arg(values: &[f64]) -> Vec<String> {
    let mut items = vec![format!("n{}", values.len())];
    items.extend(values.iter().map(|v| bits(*v)));
    items
}

/// Parses one item of the text.
fn parse<T: FromStr>(text: Option<&&str>) -> Result<T, String> {
    let item = text.ok_or("a fixture row lacks an argument")?;
    item.parse().map_err(|_| format!("cannot read {item}"))
}

/// Parses `count` numbers at the given positions.
fn numbers<const N: usize>(a: &[&str], at: [usize; N]) -> Result<[f64; N], String> {
    let mut out = [0.0; N];
    for (slot, i) in out.iter_mut().zip(at) {
        *slot = parse(a.get(i))?;
    }
    Ok(out)
}

/// Parses a list with commas.
fn list(text: Option<&&str>) -> Result<Vec<f64>, String> {
    let text = text.ok_or("a fixture row lacks a list")?;
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().map_err(|_| format!("cannot read {t}")))
        .collect()
}

/// Flat real and imaginary parts.
fn flat(values: &[Complex<f64>]) -> Vec<f64> {
    values.iter().flat_map(|z| [z.re, z.im]).collect()
}

/// Items of the numbers as bits.
fn all_bits(values: &[f64]) -> Vec<String> {
    values.iter().map(|v| bits(*v)).collect()
}

/// The forward transform with its scratch.
fn transform(a: &[f64], p: [f64; 4], out: &mut [f64]) -> Result<(), Error> {
    let [mu, bias, dln, offset] = p;
    let len = fht_scratch_len(a.len()).ok_or(Error::Overflow {
        function: "fht_scratch_len",
    })?;
    let mut scratch = vec![Complex::ZERO; len];
    fht(a, mu, dln, offset, bias, out, &mut scratch)
}

/// The samples of the Gaussian pair that the fixture checks.
fn selected(out: &[f64], dln: f64) -> Vec<f64> {
    let mut x = -127.5 * dln;
    out.iter()
        .filter_map(|v| {
            let k = x.exp();
            x += dln;
            (k > 0.1 && k < 5.0).then_some(*v)
        })
        .collect()
}

/// Runs the function of one row.
fn compute(name: &str, a: &[&str], scale: f64) -> Result<Computed, String> {
    let eps = f64::EPSILON;
    Ok(match name {
        "ln_gamma" => {
            let [re, im] = numbers(a, [0, 1])?;
            let outcome =
                ln_gamma(Complex::new(re, im)).map(|z| (vec![z.re, z.im], vec![z.re, z.im]));
            Computed {
                args: all_bits(&[re, im]),
                outcome,
                limit: 64.0 * eps * scale,
            }
        }
        "low_ringing_offset" => {
            let p = numbers(a, [0, 1, 2, 3])?;
            let outcome = low_ringing_offset(p[0], p[1], p[2], p[3]).map(|v| (vec![v], vec![v]));
            Computed {
                args: all_bits(&p),
                outcome,
                limit: 128.0 * eps * scale,
            }
        }
        "coefficients" => {
            let [mu, bias, dln, offset] = numbers(a, [0, 1, 3, 4])?;
            let n: usize = parse(a.get(2))?;
            let mut out = vec![Complex::ZERO; n / 2 + 1];
            let outcome =
                coefficients(mu, bias, n, dln, offset, &mut out).map(|()| (flat(&out), flat(&out)));
            let mut args = all_bits(&[mu, bias]);
            args.push(format!("i{n}"));
            args.extend(all_bits(&[dln, offset]));
            Computed {
                args,
                outcome,
                limit: 128.0 * eps * scale,
            }
        }
        "fht" => {
            let p = numbers(a, [0, 1, 2, 3])?;
            let input = list(a.get(4))?;
            let mut out = vec![0.0; input.len()];
            let outcome = transform(&input, p, &mut out).map(|()| (out.clone(), out));
            let mut args = all_bits(&p);
            args.extend(slice_arg(&input));
            Computed {
                args,
                outcome,
                limit: 512.0 * eps * scale,
            }
        }
        "gaussian_pair" => {
            let [mu, dln] = numbers(a, [0, 1])?;
            let input = list(a.get(2))?;
            let mut out = vec![0.0; input.len()];
            let outcome = transform(&input, [mu, 0.0, dln, 0.0], &mut out)
                .map(|()| (out.clone(), selected(&out, dln)));
            let mut args = all_bits(&[mu, dln]);
            args.extend(slice_arg(&input));
            Computed {
                args,
                outcome,
                limit: (1.6e-6 + 8.0 * eps) * scale,
            }
        }
        _ => return Err(format!("no public Rust function is known for {name}")),
    })
}

/// The C status number and the detail field of a library error.
fn status(e: &Error) -> (i32, &'static str) {
    match e {
        Error::InvalidInput { name, .. } => (1, name),
        Error::Length { name, .. } => (2, name),
        Error::Overflow { function } => (3, function),
        _ => (5, "internal"),
    }
}

/// Items of a list, or `-`.
fn join(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(",")
    }
}

/// Checks the result against the fixture value.
fn check(got: &[f64], want: &[f64], limit: f64) -> Result<(), String> {
    if got.len() != want.len() {
        return Err(format!(
            "{} values, the fixture has {}",
            got.len(),
            want.len()
        ));
    }
    for (g, w) in got.iter().zip(want) {
        // A NaN difference is not within the limit.
        if (g - w).abs().is_nan() || (g - w).abs() > limit {
            return Err(format!("{g} differs from {w}"));
        }
    }
    Ok(())
}

/// The whole output and the number of `R` lines.
pub(crate) fn render() -> Result<(String, usize), String> {
    let mut names: Vec<&str> = FIXTURES
        .lines()
        .skip(2)
        .filter_map(|l| l.split('\t').next())
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut text = String::new();
    let mut count = 0;
    for (index, line) in FIXTURES.lines().enumerate().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        let [name, argument_text, error, value, scale] = c[..] else {
            return Err(format!("line {} has no five fields", index + 1));
        };
        let case = format!("{name}:{}", index + 1);
        if EXCEPTIONS.iter().any(|(listed, _)| *listed == case) {
            continue;
        }
        let number = names
            .iter()
            .position(|n| *n == name)
            .ok_or("unknown name")?;
        let a: Vec<&str> = argument_text.split(';').collect();
        let scale: f64 = scale.parse().map_err(|_| format!("{case}: no scale"))?;
        let done = compute(name, &a, scale).map_err(|e| format!("{case}: {e}"))?;
        let (results, code, detail) = match (&done.outcome, error.is_empty()) {
            (Ok((printed, compared)), true) => {
                let want = list(Some(&value)).map_err(|e| format!("{case}: {e}"))?;
                check(compared, &want, done.limit).map_err(|e| format!("{case}: {e}"))?;
                (all_bits(printed), 0, "-")
            }
            (Err(e), false) => (Vec::new(), status(e).0, status(e).1),
            (Ok(_), false) => return Err(format!("{case}: the fixture expects the error {error}")),
            (Err(e), true) => return Err(format!("{case}: unexpected error {e:?}")),
        };
        let fields = [
            "R",
            "f64",
            &number.to_string(),
            &case,
            &join(&done.args),
            &join(&results),
            &code.to_string(),
            detail,
        ];
        text.push_str(&fields.join("\t"));
        text.push('\n');
        count += 1;
    }
    text.push_str(&["END", &count.to_string()].join("\t"));
    text.push('\n');
    Ok((text, count))
}

/// Prints the results.
pub(crate) fn main() -> ExitCode {
    match render() {
        Ok((text, _)) => match std::io::stdout().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(message) => {
            drop(writeln!(std::io::stderr(), "fixture_results: {message}"));
            ExitCode::FAILURE
        }
    }
}
