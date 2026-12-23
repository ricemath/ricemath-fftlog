import * as wrapper from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";

// The few parts of Office.js that this page uses (no typings package).
type ErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
declare const Office: { onReady(callback?: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: ErrorCode, message?: string) => Error;
  ErrorCode: { invalidNumber: ErrorCode; notAvailable: ErrorCode; invalidValue: ErrorCode };
};

/** Every id of `functions.json`, with its function. No other entry. */
const handlers = {
  LN_GAMMA: f.lnGamma,
  COEFFICIENTS: f.coefficients,
  LOW_RINGING_OFFSET: f.lowRingingOffset,
  LOG_GRID: f.logGrid,
  RECIPROCAL_CENTER: f.reciprocalCenter,
  FHT_SCRATCH_LEN: f.fhtScratchLen,
  FHT: f.fht,
  IFHT: f.ifht,
  MELLIN_SCRATCH_LEN: f.mellinScratchLen,
  MELLIN: f.mellin,
  INVERSE_MELLIN: f.inverseMellin,
  SPHERICAL_BESSEL: f.sphericalBessel,
  ISPHERICAL_BESSEL: f.isphericalBessel,
  FHT_U_SCRATCH_LEN: f.fhtUScratchLen,
  FHT_U: f.fhtU,
  IFHT_U: f.ifhtU,
  SPHERICAL_BESSEL_U: f.sphericalBesselU,
  ISPHERICAL_BESSEL_U: f.isphericalBesselU,
  MELLIN_U: f.mellinU,
  AMPLITUDE_PHASE_STD: f.amplitudePhaseStd,
};

/** Load the module, give the engine and the errors, then associate each id. */
async function register(): Promise<void> {
  await Office.onReady();
  await wrapper.init(fetch(new URL("../../../ricemath_fftlog.wasm", import.meta.url)));
  setEngine({ f64: wrapper });
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(handlers)) {
    CustomFunctions.associate(id, fn as (...args: never[]) => unknown);
  }
}

// Only inside Excel: Office.js is loaded by the page and defines `Office`.
if (typeof Office !== "undefined") {
  void register();
}
