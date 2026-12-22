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
