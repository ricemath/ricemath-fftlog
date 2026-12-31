import * as api from './index.js';

// Type check of the public API: this file must compile with `tsc -p wasm/js`. It does not run.
import { FftlogError, coefficients, complexNew, fht, fhtScratchLen, ifht, init, lnGamma, logGrid, lowRingingOffset, reciprocalCenter } from './index.js';

export async function check(): Promise<void> {
  await init();
  const z: [number, number] = lnGamma(1, 0);
  const w: [number, number] = complexNew(z[0], z[1]);
  const c: number = reciprocalCenter(w[0] + 1, 0);
  const o: number = lowRingingOffset(0, 0, 0.1, 0);
  const s: bigint = fhtScratchLen(8n);
  const g: Float64Array = logGrid(c, 0.1, 8);
  const k: Float64Array = coefficients(0, 0, 8, 0.1, o);
  const y: Float64Array = fht(g, 0, 0.1, 0, 0);
  const x: Float64Array = ifht([1, 2, 3], 0, 0.1, 0, 0);
  try {
    fht([], 0, 0.1, 0, 0);
  } catch (e) {
    if (e instanceof FftlogError) {
      const t: string = e.kind + e.argument + e.reason;
      void t;
    }
  }
  const real: api.RealUncertainty = api.sphericalBessel([1, 2, 3, 4], 0, .25, 0, 0, .1);
  const inverse: api.RealUncertainty = api.isphericalBessel(real.values, 0, .25, 0, 0, real.stdDev);
  const forward: api.RealUncertainty = api.fht([1, 2, 3, 4], 0, .25, 0, 0, [.1, .1, .1, .1]);
  const backward: api.RealUncertainty = api.ifht(forward.values, 0, .25, 0, 0, forward.stdDev);
  const spectrum: api.ComplexUncertainty = api.mellin([1, 2, 3, 4], .25, .3, .1);
  const samples: Float64Array = api.inverseMellin(spectrum.values, .25, .3);
  const uncertainty: [number, number] = api.amplitudePhaseStd(3, 4, .01, .01, 0);
  const ogata: [number, number] = api.hankelOgata(v => Math.exp(-v*v/2), 0, 1, 40, .05);
  const scratch: bigint = api.mellinScratchLen(8) + api.fhtUScratchLen(8);
  void [s, k, y, x, inverse, backward, samples, uncertainty, ogata, scratch];
}

export function checkNumberForms(): void {
  const scalar: number = api.reciprocalCenterF32(3, 0);
  const pair: [number, number] = api.lnGammaF32(5, 0);
  const array: Float32Array = api.fhtF32([1, 1, 1, 1], 0, .25, 0, 0);
  const ratio: api.Ratio = {num: 1n, den: 2n};
  const rounded: number = api.reciprocalCenterRatio(2n, ratio);
  const covariance: [number, number] = api.amplitudePhaseStdRatio(3n, 4n, ratio, ratio, 0n);
  void [scalar, pair, array, rounded, covariance];
  // @ts-expect-error Real ratio inputs must use bigint parts.
  api.reciprocalCenterRatio(2, 0n);
  // @ts-expect-error Denominators must be bigint.
  api.reciprocalCenterRatio({num: 1n, den: 2}, 0n);
}
