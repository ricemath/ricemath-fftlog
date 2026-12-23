import { readFileSync } from "node:fs";

/** One data row of a fixture file. */
export interface FixtureRow {
  fn: string;
  args: string[];
  error: string;
  value: string;
  scale: string;
}

/** The rows of a fixture file: `#` lines and the header are skipped, fields are tabs. */
export function readFixtureRows(path: string): FixtureRow[] {
  const rows: FixtureRow[] = [];
  for (const line of readFileSync(path, "utf8").split("\n")) {
    if (line === "" || line.startsWith("#") || line.startsWith("function\t")) {
      continue;
    }
    const [fn = "", args = "", error = "", value = "", scale = ""] = line.split("\t");
    rows.push({ fn, args: args.split(";"), error, value, scale });
  }
  return rows;
}

/** The numbers of a list with commas. An empty field is an empty list. */
export function numberList(text: string): number[] {
  return text === "" ? [] : text.split(",").map(Number);
}

/** The 16 hex digits of the bits of each number, as text. */
export function bitsOf(values: readonly number[]): string[] {
  return values.map((v) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  });
}
