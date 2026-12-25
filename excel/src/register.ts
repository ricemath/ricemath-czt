import { createCzt } from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as fn from "./functions.ts";

// The few Office.js names that this file uses. No typings package is needed.
declare const Office: { onReady(callback: () => void): Promise<unknown> } | undefined;
declare const CustomFunctions:
  | {
      associate(id: string, fn: (...args: never[]) => unknown): void;
      Error: new (code: string, message?: string) => Error;
      ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
    }
  | undefined;

/** Every custom function id, with the function that Excel calls. */
export const FUNCTION_MAP: Readonly<Record<string, (...args: never[]) => unknown>> = {
  AMPLITUDE_PHASE_U: fn.amplitudePhaseU,
  BAND_FREQUENCIES: fn.bandFrequencies,
  CZT: fn.czt,
  CZT_BATCH: fn.cztBatch,
  CZT_SPIRAL: fn.cztSpiral,
  CZT_U: fn.cztU,
  DIRECT: fn.direct,
  DTFT_BAND: fn.dtftBand,
  DTFT_BAND_REAL: fn.dtftBandReal,
  DTFT_BAND_REAL_U: fn.dtftBandRealU,
  DTFT_BAND_U: fn.dtftBandU,
  FRFT: fn.frft,
  FRFT_INVERSE: fn.frftInverse,
  FRFT_U: fn.frftU,
  SCRATCH_LEN: fn.scratchLen,
  ZOOM_FFT: fn.zoomFft,
  ZOOM_FFT_U: fn.zoomFftU,
};

async function start(): Promise<void> {
  if (CustomFunctions === undefined) {
    throw new Error("CustomFunctions is not available: open the page inside Excel");
  }
  const custom = CustomFunctions;
  const response = await fetch(new URL("ricemath_czt.wasm", document.baseURI));
  if (!response.ok) {
    throw new Error(`cannot load ricemath_czt.wasm: ${String(response.status)}`);
  }
  const api = await createCzt(await response.arrayBuffer(), 64);
  setEngine({ f64: api });
  const codes: Record<ExcelErrorCode, string> = {
    "#NUM!": custom.ErrorCode.invalidNumber,
    "#N/A": custom.ErrorCode.notAvailable,
    "#VALUE!": custom.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new custom.Error(codes[code], message));
  for (const [id, fun] of Object.entries(FUNCTION_MAP)) {
    custom.associate(id, fun);
  }
}

if (typeof Office !== "undefined") {
  void Office.onReady(() => {
    void start();
  });
}
