// node web/openshock/decode.test.mjs: encode frames as the firmware's encoders do, decode them back.
import assert from 'node:assert/strict';
import { decode } from './decode.mjs';

const word = ([d0, d1]) => ((d0 | 0x8000) | (d1 << 16)) >>> 0;   // level0 high, level1 low
const encode = (pre, one, zero, value, bits, post) => {
  const out = [word(pre)];
  for (let i = bits - 1; i >= 0; i--) out.push(word((value >> BigInt(i)) & 1n ? one : zero));
  if (post) out.push(word(post));
  return out;
};
const sum8 = (v) => { let s = 0n; for (let i = 0n; i < 4n; i++) s += (v >> (8n * i)) & 0xffn; return s & 0xffn; };
const rin = (n) => BigInt((~(((n & 1) << 3) | ((n & 2) << 1) | ((n & 4) >> 1) | ((n & 8) >> 3))) & 0xf);
const US = 1_000_000;   // 1 MHz RMT resolution, as RFTransmitter configures it

// CaiXianlin: vibrate, id 12345, channel 0, intensity 99
{
  const payload = (12345n << 16n) | (0n << 12n) | (2n << 8n) | 99n;
  const data = ((payload << 8n) | sum8(payload)) << 3n;
  assert.deepEqual(decode(encode([1400, 750], [750, 250], [250, 750], data, 43), US),
    { model: 'caixianlin', id: 12345, channel: 0, type: 'vibrate', intensity: 99, intensityMax: 99, ok: true });
}
// Petrainer: shock, id 4321, intensity 40
{
  const n = 0, data = (BigInt(0x80 | (1 << n)) << 32n) | (4321n << 16n) | (40n << 8n) | BigInt((~(0x01 | (0x80 >> n))) & 0xff);
  assert.deepEqual(decode(encode([750, 750], [200, 1500], [200, 750], data, 40, [200, 7000]), US),
    { model: 'petrainer', id: 4321, type: 'shock', intensity: 40, intensityMax: 100, ok: true });
}
// Petrainer 998DR: light, id 777, intensity 10, channel 1
{
  const t = 8, ch = 0b1000, data = (BigInt(ch) << 36n) | (BigInt(t) << 32n) | (777n << 16n) | (10n << 8n) | (rin(t) << 4n) | rin(ch);
  assert.deepEqual(decode(encode([1500, 750], [750, 250], [250, 750], data, 40, [250, 3750]), US),
    { model: 'petrainer998dr', id: 777, channel: 1, type: 'light', intensity: 10, intensityMax: 100, ok: true });
}
// Wellturn T330: vibrate, id 1000, intensity 55
{
  const tv = 0b01110010n, data = ((tv & 0xf0n) << 28n | (1000n << 16n) | (55n << 8n) | ((tv & 0xfn) << 4n)) << 1n;
  assert.deepEqual(decode(encode([960, 790], [220, 980], [220, 580], data, 41, [220, 135]), US),
    { model: 'wellturnt330', id: 1000, channel: 0, type: 'vibrate', intensity: 55, intensityMax: 100, ok: true });
}
// D80: shock, id 0xBEEF, intensity 50% -> 7 of 15
{
  const payload = 0x04000000n | (0xbeefn << 8n) | (1n << 6n) | (1n << 4n) | 7n;
  const data = (payload << 8n) | sum8(payload);
  assert.deepEqual(decode(encode([1900, 4000], [900, 300], [300, 900], data, 40, [200, 2200]), US),
    { model: 'd80', id: 0xbeef, channel: 1, type: 'shock', intensity: 7, intensityMax: 15, ok: true });
}
// a corrupted checksum still decodes, flagged; a WS2812 frame is no command
{
  const payload = (1n << 16n) | (1n << 8n) | 5n;
  const bad = ((payload << 8n) | ((sum8(payload) + 1n) & 0xffn)) << 3n;
  assert.equal(decode(encode([1400, 750], [750, 250], [250, 750], bad, 43), US).ok, false);
  assert.equal(decode(Array(24).fill(word([8, 4])), 100_000), null);
  assert.equal(decode([], US), null);
}
console.log('decode: all protocols round-trip');
