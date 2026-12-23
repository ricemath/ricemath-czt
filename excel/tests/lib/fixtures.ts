import { readFileSync } from "node:fs";

/** One row of tests/fixtures/values.tsv. */
export interface FixtureRow {
  readonly function: string;
  readonly args: string[];
  readonly error: string;
  readonly value: number[];
  readonly scale: number;
}

/** Parse a list with commas. An empty text gives an empty list. */
export function list(text: string): number[] {
  return text === "" ? [] : text.split(",").map(Number);
}

/** Read a fixture file: lines with # are skipped, the header is skipped, fields have tabs. */
export function readFixtures(path: string): FixtureRow[] {
  const lines = readFileSync(path, "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"));
  return lines.slice(1).map((line) => {
    const [name = "", args = "", error = "", value = "", scale = ""] = line.split("\t");
    return {
      function: name,
      args: args.split(";"),
      error,
      value: list(value),
      scale: scale === "" ? 0 : Number(scale),
    };
  });
}

/** The bits of a double as a hex text. */
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16);
}
