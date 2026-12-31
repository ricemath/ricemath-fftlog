/** Why a function gave no result. */
export class FftlogError extends Error {
  constructor(kind: string, argument: string, reason: string);
  /** `invalid-input`, `length`, `overflow`, `null` or `internal`. */
  kind: string;
  /** Name of the argument, as in this file. */
  argument: string;
  /** The rule that the argument breaks. */
  reason: string;
}

/** Load the WebAssembly module once, before any other function. */
export function init(
  source?: BufferSource | WebAssembly.Module | Response | Promise<Response> | URL | string,
): Promise<void>;

export function complexNew(re: number, im: number): [number, number];
export function lnGamma(re: number, im: number): [number, number];
export function reciprocalCenter(center: number, offset: number): number;
export function lowRingingOffset(mu: number, bias: number, dln: number, initial: number): number;
export function fhtScratchLen(n: number | bigint): bigint;
export function logGrid(center: number, dln: number, n: number | bigint): Float64Array;
/** Interleaved `re, im` values: `n / 2 + 1` complex items. */
export function coefficients(mu: number, bias: number, n: number | bigint, dln: number, offset: number): Float64Array;
export function fht(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number): Float64Array;
export function ifht(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number): Float64Array;
/** Size of the module memory in bytes. */
export function memoryBytes(): number;

export interface RealUncertainty { values: Float64Array; stdDev: Float64Array; }
export interface ComplexUncertainty { values: Float64Array; covariance: Float64Array; }
export function fht(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function ifht(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function sphericalBessel(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number): Float64Array;
export function sphericalBessel(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function isphericalBessel(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number): Float64Array;
export function isphericalBessel(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function mellin(a: ArrayLike<number>, dln: number, c: number): Float64Array;
export function mellin(a: ArrayLike<number>, dln: number, c: number, stdDev: number | ArrayLike<number>): ComplexUncertainty;
export function inverseMellin(a: ArrayLike<number>, dln: number, c: number): Float64Array;
export function fhtUScratchLen(n: number | bigint): bigint;
export function mellinScratchLen(n: number | bigint): bigint;
export function amplitudePhaseStd(re: number, im: number, varRe: number, varIm: number, cov: number): [number, number];
export function hankelOgata(fn: (x: number) => number, nu: number, k: number, n: number | bigint, h: number): [number, number];
export function fhtU(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function ifhtU(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function sphericalBesselU(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function isphericalBesselU(a: ArrayLike<number>, mu: number, dln: number, offset: number, bias: number, stdDev: number | ArrayLike<number>): RealUncertainty;
export function mellinU(a: ArrayLike<number>, dln: number, c: number, stdDev: number | ArrayLike<number>): ComplexUncertainty;

export * from './number_forms.js';
