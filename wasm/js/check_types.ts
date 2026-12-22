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
  void [s, k, y, x];
}
