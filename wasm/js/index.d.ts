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
