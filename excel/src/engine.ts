import type { CztApi } from "../../wasm/js/index.d.ts";

/** The loaded wrapper. Only the f64 side is used. */
export interface Engine {
  readonly f64: CztApi;
}

/** Excel error codes. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | undefined;

const plainFactory: ErrorFactory = (code, message) => {
  const error = new Error(`${code} ${message}`);
  error.name = code;
  return error;
};

let factory: ErrorFactory = plainFactory;

/** Set the engine that all functions use. */
export function setEngine(value: Engine): void {
  current = value;
}

/** Get the engine. Throws before setEngine. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Set the error factory. The add-in passes CustomFunctions.Error. */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

/** Make an Excel error. */
export function excelError(code: ExcelErrorCode, message: string): Error {
  return factory(code, message);
}

function isCztError(value: unknown): value is Error & { kind: string } {
  return value instanceof Error && value.name === "CztError" && "kind" in value;
}

/** Run fn. A wrapper error becomes an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (isCztError(error)) {
      const code: ExcelErrorCode =
        error.kind === "InvalidInput" || error.kind === "NoValue" ? "#NUM!" : "#VALUE!";
      throw excelError(code, error.message);
    }
    throw error;
  }
}
