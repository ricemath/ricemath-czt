import { createCzt, CztError, type CztApi, type Values, type Count } from '../js/index.js';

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
  return api;
}
void client;
