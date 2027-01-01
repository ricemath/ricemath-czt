import { CztError } from './index.js';

/** @param {unknown} value @param {string} name @returns {bigint} */
function integer(value, name) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    throw new CztError('InvalidInput', name, 'must be a signed 64-bit bigint');
  }
  return value;
}

/** Convert an integer only if f64 holds it exactly.
 * @param {bigint} value @param {string} name @returns {number} */
export function integerReal(value, name) {
  const exact = integer(value, name);
  const rounded = Number(exact);
  if (BigInt(rounded) !== exact) {
    throw new CztError('InvalidInput', name, 'integer must be exactly representable in f64');
  }
  return rounded;
}

/** Round one ratio to nearest f64, with ties to even.
 * @param {import('./number-forms.js').ExactInput} value
 * @param {string} name @returns {number} */
export function ratioReal(value, name) {
  if (typeof value === 'bigint') return integerReal(value, name);
  if (value === null || typeof value !== 'object') {
    throw new CztError('InvalidInput', name, 'must be a bigint or a ratio with bigint parts');
  }
  let n = integer(value.num, name), d = integer(value.den, name);
  if (d === 0n) throw new CztError('InvalidInput', name, 'denominator must not be zero');
  const sign = (n < 0n) !== (d < 0n) ? -1 : 1;
  if (n < 0n) n = -n;
  if (d < 0n) d = -d;
  if (n === 0n) return 0;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  if (shift >= 0) n <<= BigInt(shift);
  else d <<= BigInt(-shift);
  let q = n / d;
  const twice = 2n * (n % d);
  if (twice > d || (twice === d && q % 2n !== 0n)) q++;
  return sign * Number(q) * 2 ** (exponent - 52);
}
