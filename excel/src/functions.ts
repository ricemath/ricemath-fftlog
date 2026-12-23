import { call, engine, invalidInput } from "./engine.ts";

const MAX_COUNT = 2 ** 31 - 1;

function count(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > MAX_COUNT) {
    throw invalidInput(name, "must be a whole number from 0 to 2147483647");
  }
  return value;
}

function column(values: Float64Array): number[][] {
  return Array.from(values, (v) => [v]);
}

/**
 * Natural logarithm of the complex gamma function.
 * @customfunction LN_GAMMA
 * @param re Real part of z (dimensionless, finite).
 * @param im Imaginary part of z (dimensionless, finite).
 * @returns One row with the fields re, im (dimensionless).
 */
export function lnGamma(re: number, im: number): number[][] {
  return [call(() => engine().f64.lnGamma(re, im))];
}

/**
 * Coefficients of the FFTLog transform as interleaved re, im values.
 * @customfunction COEFFICIENTS
 * @param mu Order of the transform (dimensionless, finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @param n Number of grid points (whole number, 0 to 2147483647).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @returns A column of n / 2 + 1 complex items, re then im (dimensionless).
 */
export function coefficients(
  mu: number,
  bias: number,
  n: number,
  dln: number,
  offset: number,
): number[][] {
  const k = count("n", n);
  return column(call(() => engine().f64.coefficients(mu, bias, k, dln, offset)));
}

/**
 * Low-ringing offset of the transform.
 * @customfunction LOW_RINGING_OFFSET
 * @param mu Order of the transform (dimensionless, finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param initial Start value of the offset in natural-log units (finite).
 * @returns The offset in natural-log units.
 */
export function lowRingingOffset(mu: number, bias: number, dln: number, initial: number): number {
  return call(() => engine().f64.lowRingingOffset(mu, bias, dln, initial));
}

/**
 * Points of the logarithmic grid.
 * @customfunction LOG_GRID
 * @param center Center of the grid (finite, greater than zero).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param n Number of points (whole number, 0 to 2147483647).
 * @returns A column of n points, in the unit of center.
 */
export function logGrid(center: number, dln: number, n: number): number[][] {
  const k = count("n", n);
  return column(call(() => engine().f64.logGrid(center, dln, k)));
}

/** The largest whole number that a double holds exactly. */
const MAX_EXACT = Number.MAX_SAFE_INTEGER;

function flat(name: string, range: number[][]): number[] {
  const out: number[] = [];
  for (const row of range) {
    for (const item of row) {
      if (typeof item !== "number") {
        throw invalidInput(name, "must hold numbers only");
      }
      out.push(item);
    }
  }
  return out;
}

function spread(name: string, value: number | number[][]): number | number[] {
  return typeof value === "number" ? value : flat(name, value);
}

function size(value: bigint): number | string {
  return value <= BigInt(MAX_EXACT) ? Number(value) : value.toString();
}

/** One row per item: `step` values, then `width` extra items. */
function rows(values: Float64Array, extra: Float64Array, width: number, step: number): number[][] {
  const out: number[][] = [];
  for (let i = 0; i * step < values.length; i += 1) {
    out.push([
      ...Array.from(values.subarray(i * step, (i + 1) * step)),
      ...Array.from(extra.subarray(i * width, (i + 1) * width)),
    ]);
  }
  return out;
}

/**
 * Center of the reciprocal grid.
 * @customfunction RECIPROCAL_CENTER
 * @param center Center of the grid (finite, greater than zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @returns The reciprocal center, in the reciprocal unit of center.
 */
export function reciprocalCenter(center: number, offset: number): number {
  return call(() => engine().f64.reciprocalCenter(center, offset));
}

/**
 * Scratch size of the transform.
 * @customfunction FHT_SCRATCH_LEN
 * @param n Number of samples (whole number, 0 to 2147483647).
 * @returns The number of complex scratch items; digit text above 2^53.
 */
export function fhtScratchLen(n: number): number | string {
  const k = count("n", n);
  return size(call(() => engine().f64.fhtScratchLen(k)));
}

/**
 * Fast Hankel transform of real samples on a logarithmic grid.
 * @customfunction FHT
 * @param a Samples, a range read row by row (sample units).
 * @param mu Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns A column of transformed values, in sample units.
 */
export function fht(
  a: number[][],
  mu: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  return column(call(() => engine().f64.fht(flat("a", a), mu, dln, offset, bias)));
}

/**
 * Inverse fast Hankel transform of real samples on a logarithmic grid.
 * @customfunction IFHT
 * @param a Samples, a range read row by row (sample units).
 * @param mu Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns A column of inverse values, in sample units.
 */
export function ifht(
  a: number[][],
  mu: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  return column(call(() => engine().f64.ifht(flat("a", a), mu, dln, offset, bias)));
}

/**
 * Scratch size of the Mellin transform.
 * @customfunction MELLIN_SCRATCH_LEN
 * @param n Number of samples (whole number, 1 to 2147483647).
 * @returns The number of complex scratch items; digit text above 2^53.
 */
export function mellinScratchLen(n: number): number | string {
  const k = count("n", n);
  return size(call(() => engine().f64.mellinScratchLen(k)));
}

/**
 * Mellin transform of real samples on a logarithmic grid.
 * @customfunction MELLIN
 * @param a Samples, a range read row by row (sample units).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param c Real part of the Mellin variable (dimensionless, finite).
 * @returns A column of interleaved re, im values, in sample units.
 */
export function mellin(a: number[][], dln: number, c: number): number[][] {
  return column(call(() => engine().f64.mellin(flat("a", a), dln, c)));
}

/**
 * Inverse Mellin transform of complex samples on a logarithmic grid.
 * @customfunction INVERSE_MELLIN
 * @param m Interleaved re, im samples, a range read row by row (sample units).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param c Real part of the Mellin variable (dimensionless, finite).
 * @returns A column of real values, in sample units.
 */
export function inverseMellin(m: number[][], dln: number, c: number): number[][] {
  return column(call(() => engine().f64.inverseMellin(flat("m", m), dln, c)));
}

/**
 * Spherical Bessel transform of real samples.
 * @customfunction SPHERICAL_BESSEL
 * @param a Samples, a range read row by row (sample units).
 * @param l Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns A column of transformed values, in sample units.
 */
export function sphericalBessel(
  a: number[][],
  l: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  return column(call(() => engine().f64.sphericalBessel(flat("a", a), l, dln, offset, bias)));
}

/**
 * Inverse spherical Bessel transform of real samples.
 * @customfunction ISPHERICAL_BESSEL
 * @param a Samples, a range read row by row (sample units).
 * @param l Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns A column of inverse values, in sample units.
 */
export function isphericalBessel(
  a: number[][],
  l: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  return column(call(() => engine().f64.isphericalBessel(flat("a", a), l, dln, offset, bias)));
}

/**
 * Scratch size of the transforms with uncertainty.
 * @customfunction FHT_U_SCRATCH_LEN
 * @param n Number of samples (whole number, 1 to 2147483647).
 * @returns The number of complex scratch items; digit text above 2^53.
 */
export function fhtUScratchLen(n: number): number | string {
  const k = count("n", n);
  return size(call(() => engine().f64.fhtUScratchLen(k)));
}

/**
 * Fast Hankel transform with the standard uncertainty of each value.
 * @customfunction FHT_U
 * @param a Samples, a range read row by row (sample units).
 * @param stdDev One standard uncertainty, or one per sample in a range (sample units, not negative).
 * @param mu Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns Rows of value, standard uncertainty, in sample units.
 */
export function fhtU(
  a: number[][],
  stdDev: number | number[][],
  mu: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  const s = spread("std_dev", stdDev);
  const r = call(() => engine().f64.fht(flat("a", a), mu, dln, offset, bias, s));
  return rows(r.values, r.stdDev, 1, 1);
}

/**
 * Inverse fast Hankel transform with the standard uncertainty of each value.
 * @customfunction IFHT_U
 * @param a Samples, a range read row by row (sample units).
 * @param stdDev One standard uncertainty, or one per sample in a range (sample units, not negative).
 * @param mu Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns Rows of value, standard uncertainty, in sample units.
 */
export function ifhtU(
  a: number[][],
  stdDev: number | number[][],
  mu: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  const s = spread("std_dev", stdDev);
  const r = call(() => engine().f64.ifht(flat("a", a), mu, dln, offset, bias, s));
  return rows(r.values, r.stdDev, 1, 1);
}

/**
 * Spherical Bessel transform with the standard uncertainty of each value.
 * @customfunction SPHERICAL_BESSEL_U
 * @param a Samples, a range read row by row (sample units).
 * @param stdDev One standard uncertainty, or one per sample in a range (sample units, not negative).
 * @param l Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns Rows of value, standard uncertainty, in sample units.
 */
export function sphericalBesselU(
  a: number[][],
  stdDev: number | number[][],
  l: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  const s = spread("std_dev", stdDev);
  const r = call(() => engine().f64.sphericalBessel(flat("a", a), l, dln, offset, bias, s));
  return rows(r.values, r.stdDev, 1, 1);
}

/**
 * Inverse spherical Bessel transform with the standard uncertainty of each value.
 * @customfunction ISPHERICAL_BESSEL_U
 * @param a Samples, a range read row by row (sample units).
 * @param stdDev One standard uncertainty, or one per sample in a range (sample units, not negative).
 * @param l Order of the transform (dimensionless, finite).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param offset Low-ringing offset in natural-log units (finite).
 * @param bias Power-law bias (dimensionless, finite).
 * @returns Rows of value, standard uncertainty, in sample units.
 */
export function isphericalBesselU(
  a: number[][],
  stdDev: number | number[][],
  l: number,
  dln: number,
  offset: number,
  bias: number,
): number[][] {
  const s = spread("std_dev", stdDev);
  const r = call(() => engine().f64.isphericalBessel(flat("a", a), l, dln, offset, bias, s));
  return rows(r.values, r.stdDev, 1, 1);
}

/**
 * Mellin transform with the covariance of each complex value.
 * @customfunction MELLIN_U
 * @param a Samples, a range read row by row (sample units).
 * @param stdDev One standard uncertainty, or one per sample in a range (sample units, not negative).
 * @param dln Grid step in natural-log units (finite, not zero).
 * @param c Real part of the Mellin variable (dimensionless, finite).
 * @returns Rows of re, im, var_re, var_im, cov_re_im (squared sample units for the last three).
 */
export function mellinU(
  a: number[][],
  stdDev: number | number[][],
  dln: number,
  c: number,
): number[][] {
  const s = spread("std_dev", stdDev);
  const r = call(() => engine().f64.mellin(flat("a", a), dln, c, s));
  return rows(r.values, r.covariance, 3, 2);
}

/**
 * Standard uncertainty of the amplitude and the phase of a complex value.
 * @customfunction AMPLITUDE_PHASE_STD
 * @param re Real part of the value (finite).
 * @param im Imaginary part of the value (finite).
 * @param varRe Variance of re (squared unit of re, not negative).
 * @param varIm Variance of im (squared unit of re, not negative).
 * @param cov Covariance of re and im (squared unit of re).
 * @returns One row with the fields amplitude_std (unit of re), phase_std (radians).
 */
export function amplitudePhaseStd(
  re: number,
  im: number,
  varRe: number,
  varIm: number,
  cov: number,
): number[][] {
  return [call(() => engine().f64.amplitudePhaseStd(re, im, varRe, varIm, cov))];
}
