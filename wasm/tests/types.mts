import { createCzt, CztError, type CztApi, type Values, type Count, type Ratio, type ExactInput } from '../js/index.js';

// Given the declarations, when a TypeScript client compiles, then every function is usable.
async function client(bytes: Uint8Array): Promise<CztApi> {
  const api = await createCzt(bytes, 32);
  const x: Values = new Float32Array([1, 0, 1, 0]);
  const m: Count = 4n;
  const a = api.complex(1, 0);
  api.cztDirect(x, 0, 0.25, m);
  api.czt(x, 0, 0.25, 4);
  api.cztSpiral(x, a, new Float64Array([0.5, 0]), 4n);
  api.bandFrequencies(0, 1, true, 4);
  api.zoomFft([1, 1], 0, 1, 2, false, 4);
  const uncertain = api.czt(x, 0, 0.25, m, [0.1, 0.2]);
  const variance: Float32Array | Float64Array = uncertain.variance;
  api.cztU(x, 0.1, 0, 0.25, m);
  api.frft(x, 0.25);
  api.frft(x, 0.25, m, 0.1);
  api.frftU(x, [0.1, 0.2], 0.25, m);
  api.frftInverse(x);
  api.dtftBand(x, 0, 0.1, m);
  api.dtftBand(x, 0, 0.1, m, 0.1);
  api.dtftBand([1, 2], 0, 0.1, m, undefined, true);
  api.dtftBandU(x, 0.1, 0, 0.1, m);
  api.dtftBandU([1, 2], 0.1, 0, 0.1, m, true);
  api.cztBatch(x, 2, 0, 0.1, 4);
  api.zoomFft([1, 1], 0, 1, 2, false, m, 0.1);
  api.zoomFftU([1, 1], 0.1, 0, 1, 2, false, m);
  api.amplitudePhaseU([1, 2], [0.1, 0.2, 0.01]);
  void variance;
  const size: bigint | null = api.cztScratchLen(2n, m);
  if (size === null) throw new CztError('Overflow', 'm', 'does not fit');
  // @ts-expect-error The result count cannot be a string.
  api.czt(x, 0, 1, '4');
  // @ts-expect-error Complex input must be numeric.
  api.cztDirect(['one'], 0, 1, 4);
  // @ts-expect-error The precision must be 32 or 64.
  await createCzt(bytes, 16);
  const ratio: Ratio = { num: 1n, den: 2n };
  const exact: ExactInput = 0n;
  api.cztDirectF32(x, 0, 0.5, m);
  api.cztRatio(x, exact, ratio, m);
  api.cztDirectRatio(x, exact, ratio, m);
  api.cztBatchRatio(x, 2, exact, ratio, m);
  api.frftRatio(x, ratio);
  api.zoomFftRatio([1, 0], 1n, 3n, 8n, true, 3);
  api.cztDirectI64(x, 0n, 1n, m);
  api.cztI64(x, 0n, 1n, m);
  api.cztBatchI64(x, 2, 0n, 1n, m);
  api.frftI64(x, 1n);
  api.zoomFftI64([1, 0], 1n, 3n, 8n, true, 3);
  api.cztF32(x, 0, 0.5, m, 0.1);
  api.frftF32(x, 0.5);
  api.frftInverseF32(x);
  api.dtftBandF32(x, 0, 0.5, m);
  api.cztBatchF32(x, 2, 0, 0.5, m);
  api.cztSpiralF32(x, a, a, m);
  api.amplitudePhaseUF32([2, 0], [1, 1, 0]);
  api.bandFrequenciesF32(1, 3, true, 3);
  api.zoomFftF32([1, 0], 1, 3, 8, true, 3);
  api.cztUF32(x, 0.1, 0, 0.5, m);
  api.frftUF32(x, 0.1, 0.5);
  api.dtftBandUF32(x, 0.1, 0, 0.5, m);
  api.zoomFftUF32([1, 0], 0.1, 1, 3, 8, true, 3);
  // @ts-expect-error A ratio parameter cannot be a number.
  api.cztRatio(x, 0, ratio, m);
  // @ts-expect-error Ratio parts must be bigint.
  api.frftRatio(x, { num: 1, den: 2 });
  // @ts-expect-error I64 parameters accept only bigint.
  api.frftI64(x, ratio);
  return api;
}
void client;
