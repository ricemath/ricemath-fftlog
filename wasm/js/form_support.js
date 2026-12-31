// Shared conversions for the generated number forms.
import {FftlogError} from './index.js';

/** @typedef {{num: bigint, den: bigint}} Ratio */

/** @param {string} name @param {unknown} value @returns {number} */
export function single(name, value) {
  if (typeof value !== 'number') throw new FftlogError('invalid-input', name, 'must be a number');
  const rounded = Math.fround(value);
  if (Number.isFinite(value) && !Number.isFinite(rounded)) {
    throw new FftlogError('invalid-input', name, 'does not fit in f32');
  }
  return rounded;
}

/** @param {unknown} value @returns {value is bigint} */
function integer64(value) {
  return typeof value === 'bigint' && value >= -(1n << 63n) && value < (1n << 63n);
}

/** Convert a signed 64-bit fraction to nearest f64, with ties to even.
 * @param {bigint} numerator @param {bigint} denominator @returns {number}
 */
function nearest(numerator, denominator) {
  const negative = (numerator < 0n) !== (denominator < 0n);
  const num = numerator < 0n ? -numerator : numerator;
  const den = denominator < 0n ? -denominator : denominator;
  if (num === 0n) return 0;
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent -= 1;
  const shift = 52 - exponent;
  const dividend = shift >= 0 ? num << BigInt(shift) : num;
  const divisor = shift >= 0 ? den : den << BigInt(-shift);
  let quotient = dividend / divisor;
  const remainder = dividend % divisor;
  if (2n * remainder > divisor || (2n * remainder === divisor && quotient % 2n !== 0n)) quotient += 1n;
  const value = Number(quotient) * 2 ** (exponent - 52);
  return negative ? -value : value;
}

/** Reject inexact integer conversion; round fractions once.
 * @param {string} name @param {bigint | Ratio} value @returns {number}
 */
export function ratioNumber(name, value) {
  if (typeof value === 'bigint') {
    if (integer64(value) && BigInt(Number(value)) === value) return Number(value);
  } else if (value !== null && typeof value === 'object' && integer64(value.num) && integer64(value.den) && value.den !== 0n) {
    return nearest(value.num, value.den);
  }
  throw new FftlogError('invalid-input', name, 'needs a 64-bit bigint held exactly by f64, or a 64-bit ratio with nonzero denominator');
}

/** Round a list without changing the caller's input.
 * @param {string} name @param {ArrayLike<number>} values @returns {number[]}
 */
export function singleList(name, values) {
  if (values === null || typeof values !== 'object' || typeof values.length !== 'number') {
    throw new FftlogError('invalid-input', name, 'must be an array of numbers');
  }
  return Array.from(values, value => single(name, value));
}

/** @param {Float64Array} values @returns {Float32Array} */
export function singleArray(values) {
  return Float32Array.from(values, value => single('result', value));
}

/** @param {[number, number]} values @returns {[number, number]} */
export function singlePair(values) {
  return [single('result', values[0]), single('result', values[1])];
}
