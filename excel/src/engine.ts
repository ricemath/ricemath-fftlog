import type * as Wrapper from "../../wasm/js/index.js";

/** The wasm wrapper, as the `f64` side of the engine. */
export interface Engine {
  f64: typeof Wrapper;
}

/** Excel error codes that a custom function can return. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Make the error that Excel shows. Part 3 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

/** The default error: an `Error` with the Excel code in `code`. */
export class CodedError extends Error {
  code: ExcelErrorCode;

  constructor(code: ExcelErrorCode, message: string) {
    super(`${code} ${message}`);
    this.name = "CodedError";
    this.code = code;
  }
}

let current: Engine | null = null;
let factory: ErrorFactory = (code, message) => new CodedError(code, message);

/** Set the engine once, after the wasm module is loaded. */
export function setEngine(value: Engine): void {
  current = value;
}

/** The engine. Throws before `setEngine`. */
export function engine(): Engine {
  if (current === null) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Replace the error factory. */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

/** Make an invalid-input error (`#NUM!`) that names the input. */
export function invalidInput(argument: string, reason: string): Error {
  return factory("#NUM!", `${argument}: ${reason}`);
}

interface WrapperFailure extends Error {
  kind: string;
  argument: string;
  reason: string;
}

function isWrapperFailure(value: unknown): value is WrapperFailure {
  return (
    value instanceof Error &&
    value.name === "FftlogError" &&
    "kind" in value &&
    typeof value.kind === "string" &&
    "argument" in value &&
    typeof value.argument === "string" &&
    "reason" in value &&
    typeof value.reason === "string"
  );
}

/** Run `fn` and map an `FftlogError` to an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!isWrapperFailure(error)) {
      throw error;
    }
    const message = `${error.argument}: ${error.reason}`;
    if (error.kind === "invalid-input" || error.kind === "null") {
      throw factory("#NUM!", message);
    }
    throw factory("#VALUE!", message);
  }
}
