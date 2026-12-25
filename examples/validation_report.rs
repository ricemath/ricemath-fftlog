//! Replay the fixture rows through the crate and write the measured error of each function.
//!
//! Run: `cargo run --offline --example validation_report -- target/validation-report.json`.
//! The output is a JSON list of records `{"name", "type", "rows", "error_rows", "worst"}`.
//! `worst` is the largest `abs(result - expected) / (eps * scale)` over the rows of one
//! fixture function; `eps` is the epsilon of the type. Without an argument the list goes to
//! standard output.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "the shared fixture reader is test code; the fixture file is checked by the gate"
)]
mod common;

use std::io::Write;

use ricemath_fftlog::{
    Complex, Float, coefficients, fht, fht_scratch_len, ifht, ln_gamma, low_ringing_offset,
};

/// The result of one function in one type.
struct Record {
    /// The fixture function.
    name: &'static str,
    /// The number of fixture rows.
    rows: usize,
    /// The number of rows where the crate returned an error.
    error_rows: usize,
    /// The largest scaled difference.
    worst: f64,
}

/// The scale of a row; a row with no scale is an error.
fn scale_of(row: &common::Row) -> Result<f64, String> {
    row.scale
        .parse::<f64>()
        .map_err(|_| format!("a row has no scale: {:?}", row.args))
}

/// Parse one argument of a row.
fn arg<T: Float>(row: &common::Row, i: usize) -> Result<T, String> {
    let text = row.args.get(i).ok_or("a row has too few arguments")?;
    text.parse::<f64>()
        .map(T::from_f64)
        .map_err(|_| format!("bad argument {text}"))
}

/// The samples of an argument list.
fn samples<T: Float>(row: &common::Row, i: usize) -> Result<Vec<T>, String> {
    let text = row.args.get(i).ok_or("a row has too few arguments")?;
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| {
            t.parse::<f64>()
                .map(T::from_f64)
                .map_err(|_| format!("bad sample {t}"))
        })
        .collect()
}

/// `abs(got - want) / (eps * scale)`.
fn scaled<T: Float>(got: T, want: f64, scale: f64) -> f64 {
    (got.to_f64() - want).abs() / (T::EPSILON.to_f64() * scale)
}

/// Fold the differences of one row into the record.
fn fold(record: &mut Record, worst: f64) {
    record.worst = record.worst.max(worst);
}

/// Replay the fixture rows of `coefficients` in the type `T`.
fn replay_coefficients<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "coefficients",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("coefficients") {
        r.rows += 1;
        let n: usize = row
            .args
            .get(2)
            .and_then(|t| t.parse().ok())
            .ok_or("bad n")?;
        let mut out = vec![Complex::ZERO; n / 2 + 1];
        let status = coefficients(
            arg::<T>(&row, 0)?,
            arg::<T>(&row, 1)?,
            n,
            arg::<T>(&row, 3)?,
            arg::<T>(&row, 4)?,
            &mut out,
        );
        if status.is_err() {
            r.error_rows += 1;
            continue;
        }
        let want: Vec<f64> = common::list(row.value);
        let scale = scale_of(&row)?;
        for (got, w) in out.iter().flat_map(|z| [z.re, z.im]).zip(want) {
            fold(&mut r, scaled(got, w, scale));
        }
    }
    Ok(r)
}

/// Replay the fixture rows of `fht` in the type `T`.
fn replay_fht<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "fht",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("fht") {
        r.rows += 1;
        let a = samples::<T>(&row, 4)?;
        let mut out = vec![T::ZERO; a.len()];
        let len = fht_scratch_len(a.len()).ok_or("no scratch length")?;
        let mut scratch = vec![Complex::ZERO; len];
        let status = fht(
            &a,
            arg::<T>(&row, 0)?,
            arg::<T>(&row, 2)?,
            arg::<T>(&row, 3)?,
            arg::<T>(&row, 1)?,
            &mut out,
            &mut scratch,
        );
        if status.is_err() {
            r.error_rows += 1;
            continue;
        }
        let want: Vec<f64> = common::list(row.value);
        let scale = scale_of(&row)?;
        for (got, w) in out.iter().zip(want) {
            fold(&mut r, scaled(*got, w, scale));
        }
    }
    Ok(r)
}

/// Replay the fixture rows of `gaussian_pair` in the type `T`.
fn replay_gaussian_pair<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "gaussian_pair",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("gaussian_pair") {
        r.rows += 1;
        let dln: f64 = row
            .args
            .get(1)
            .and_then(|t| t.parse().ok())
            .ok_or("bad dln")?;
        let a = samples::<T>(&row, 2)?;
        let mut out = vec![T::ZERO; a.len()];
        let len = fht_scratch_len(a.len()).ok_or("no scratch length")?;
        let mut scratch = vec![Complex::ZERO; len];
        let status = fht(
            &a,
            arg::<T>(&row, 0)?,
            T::from_f64(dln),
            T::ZERO,
            T::ZERO,
            &mut out,
            &mut scratch,
        );
        if status.is_err() {
            r.error_rows += 1;
            continue;
        }
        let mut x = -127.5 * dln;
        let mut selected = Vec::new();
        for v in &out {
            let k = x.exp();
            x += dln;
            if k > 0.1 && k < 5.0 {
                selected.push(*v);
            }
        }
        let want: Vec<f64> = common::list(row.value);
        if selected.len() != want.len() {
            return Err("gaussian_pair: the selected length differs".into());
        }
        let scale = scale_of(&row)?;
        for (got, w) in selected.into_iter().zip(want) {
            fold(&mut r, scaled(got, w, scale));
        }
    }
    Ok(r)
}

/// Replay the fixture rows of `ln_gamma` in the type `T`.
fn replay_ln_gamma<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "ln_gamma",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("ln_gamma") {
        r.rows += 1;
        let z = Complex::new(arg::<T>(&row, 0)?, arg::<T>(&row, 1)?);
        let Ok(got) = ln_gamma(z) else {
            r.error_rows += 1;
            continue;
        };
        let want: Vec<f64> = common::list(row.value);
        let scale = scale_of(&row)?;
        for (g, w) in [got.re, got.im].into_iter().zip(want) {
            fold(&mut r, scaled(g, w, scale));
        }
    }
    Ok(r)
}

/// Replay the fixture rows of `low_ringing_offset` in the type `T`.
fn replay_low_ringing_offset<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "low_ringing_offset",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("low_ringing_offset") {
        r.rows += 1;
        let status = low_ringing_offset(
            arg::<T>(&row, 0)?,
            arg::<T>(&row, 1)?,
            arg::<T>(&row, 2)?,
            arg::<T>(&row, 3)?,
        );
        let Ok(got) = status else {
            r.error_rows += 1;
            continue;
        };
        let want: f64 = row.value.parse().map_err(|_| "bad value")?;
        fold(&mut r, scaled(got, want, scale_of(&row)?));
    }
    Ok(r)
}

/// Replay the fixture rows of `fht` in reverse through `ifht` in the type `T`.
fn replay_ifht<T: Float>() -> Result<Record, String> {
    let mut r = Record {
        name: "ifht",
        rows: 0,
        error_rows: 0,
        worst: 0.0,
    };
    for row in common::rows("fht") {
        r.rows += 1;
        let transformed: Vec<T> = common::list::<f64>(row.value)
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; transformed.len()];
        let len = fht_scratch_len(transformed.len()).ok_or("no scratch length")?;
        let mut scratch = vec![Complex::ZERO; len];
        let status = ifht(
            &transformed,
            arg::<T>(&row, 0)?,
            arg::<T>(&row, 2)?,
            arg::<T>(&row, 3)?,
            arg::<T>(&row, 1)?,
            &mut out,
            &mut scratch,
        );
        if status.is_err() {
            r.error_rows += 1;
            continue;
        }
        let want_text = row.args.get(4).ok_or("a row has too few arguments")?;
        let want: Vec<f64> = common::list(want_text);
        if out.len() != want.len() {
            return Err("ifht: the output length differs".into());
        }
        let scale = scale_of(&row)?;
        for (got, w) in out.iter().zip(want) {
            fold(&mut r, scaled(*got, w, scale));
        }
    }
    Ok(r)
}

/// Replay all functions in the type `T`.
fn replay<T: Float>() -> Result<Vec<Record>, String> {
    Ok(vec![
        replay_coefficients::<T>()?,
        replay_fht::<T>()?,
        replay_gaussian_pair::<T>()?,
        replay_ln_gamma::<T>()?,
        replay_low_ringing_offset::<T>()?,
        replay_ifht::<T>()?,
    ])
}

/// Write the records of one type as JSON items.
fn items(kind: &str, records: &[Record], out: &mut Vec<String>) {
    for r in records {
        out.push(format!(
            "  {{\"name\":\"{}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"worst\":{:e}}}",
            r.name, r.rows, r.error_rows, r.worst
        ));
    }
}

/// Build the report and write it.
fn run() -> Result<(), String> {
    let mut lines = Vec::new();
    items("f64", &replay::<f64>()?, &mut lines);
    items("f32", &replay::<f32>()?, &mut lines);
    let text = format!("[\n{}\n]\n", lines.join(",\n"));
    if let Some(path) = std::env::args().nth(1) {
        std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))
    } else {
        std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(|e| format!("standard output: {e}"))
    }
}

fn main() {
    if let Err(message) = run() {
        let _ = writeln!(std::io::stderr(), "validation_report: {message}");
        std::process::exit(1);
    }
}
