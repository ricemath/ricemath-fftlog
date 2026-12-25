import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: node --experimental-strip-types example.ts <wasm file>");
}
await wrapper.init(readFileSync(path));
setEngine({ f64: wrapper });

/** The cell text for a result: the first number of a range, 12 significant digits. */
function show(value: number | string | number[][]): string {
  if (typeof value === "string") {
    return value;
  }
  const first = typeof value === "number" ? value : (value[0] ?? [])[0];
  return typeof first === "number" ? String(Number(first.toPrecision(12))) : "";
}

/** Print one row of the table: the formula and the cell as Excel shows it. */
function row(formula: string, run: () => number | string | number[][]): void {
  let cell: string;
  try {
    cell = show(run());
  } catch (error: unknown) {
    const code = error instanceof Error && "code" in error ? String(error.code) : "#VALUE!";
    const text = error instanceof Error ? error.message.slice(code.length + 1) : String(error);
    cell = `${code} (${text})`;
  }
  console.log(`${formula.padEnd(44)} ${cell}`);
}

const samples = [[1], [2], [3], [4]];
row("=FFTLOG.LN_GAMMA(0.25, 0.125)", () => functions.lnGamma(0.25, 0.125));
row("=FFTLOG.LOG_GRID(2, 0.1, 3)", () => functions.logGrid(2, 0.1, 3));
row("=FFTLOG.RECIPROCAL_CENTER(2, 0.1)", () => functions.reciprocalCenter(2, 0.1));
row("=FFTLOG.FHT_SCRATCH_LEN(8)", () => functions.fhtScratchLen(8));
row("=FFTLOG.FHT(A1:A4, 0, 0.1, 0, 0)", () => functions.fht(samples, 0, 0.1, 0, 0));
row("=FFTLOG.LOG_GRID(-1, 0.1, 3)", () => functions.logGrid(-1, 0.1, 3));
row("=FFTLOG.FHT_U(A1:A4, B1:B2, 0, 0.1, 0, 0)", () =>
  functions.fhtU(samples, [[1], [1]], 0, 0.1, 0, 0),
);
