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
