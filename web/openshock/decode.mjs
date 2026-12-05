// Decodes the 433 MHz frames OpenShock firmware transmits, from raw RMT symbols as the emulator
// reports them ({"t":"rmt","pin","tick_ps","sym":[...]}). The layouts are the firmware's encoders:
// Firmware/components/protocols/src/{CaiXianlin,Petrainer,Petrainer998DR,T330,D80}Encoder.cpp.
// An RMT word holds duration0 (bits 0..14), level0 (bit 15), duration1 (16..30), level1 (bit 31).

/** The (high µs, low µs) pairs of a frame, from RMT words and the tick length in picoseconds. */
export function pulses(symbols, tickPs) {
  const us = tickPs / 1e6;
  return symbols.map((w) => {
    const d0 = w & 0x7fff, l0 = (w >>> 15) & 1, d1 = (w >>> 16) & 0x7fff, l1 = (w >>> 31) & 1;
    const high = (l0 ? d0 : 0) + (l1 ? d1 : 0), low = (l0 ? 0 : d0) + (l1 ? 0 : d1);
    return [high * us, low * us];
  });
}

const near = (v, want) => Math.abs(v - want) <= Math.max(60, want * 0.2);
const sum8 = (v, bytes) => { let s = 0; for (let i = 0; i < bytes; i++) s += Number((v >> BigInt(8 * i)) & 0xffn); return s & 0xff; };
const field = (v, shift, bits) => Number((v >> BigInt(shift)) & ((1n << BigInt(bits)) - 1n));
const reverseInverseNibble = (n) => (~(((n & 1) << 3) | ((n & 2) << 1) | ((n & 4) >> 1) | ((n & 8) >> 3))) & 0xf;

// Each protocol: its preamble, symbol count, how one data symbol reads as a bit, the bit count,
// and how the bits read as a command. `ok` is the frame's own check (checksum or inverted copy).
const PROTOCOLS = [
  {
    model: 'caixianlin', preamble: [1400, 750], symbols: 44, bits: 43, bit: ([h, l]) => h > l,
    parse(v) {
      const data = v >> 3n, payload = data >> 8n;
      const type = { 1: 'shock', 2: 'vibrate', 3: 'sound', 4: 'light' }[field(payload, 8, 4)];
      return { id: field(payload, 16, 16), channel: field(payload, 12, 4), type, intensity: field(payload, 0, 8), ok: sum8(payload, 4) === field(data, 0, 8) && (v & 7n) === 0n };
    },
  },
  {
    model: 'petrainer', preamble: [750, 750], symbols: 42, bits: 40, bit: ([, l]) => l > 1100,
    parse(v) {
      const typeVal = field(v, 32, 8), n = [1, 2, 4].indexOf(typeVal & 0x7f);
      const typeSum = (~(0x01 | (0x80 >> n))) & 0xff;
      return { id: field(v, 16, 16), type: ['shock', 'vibrate', 'sound'][n], intensity: field(v, 8, 8), ok: n >= 0 && (typeVal & 0x80) !== 0 && field(v, 0, 8) === typeSum };
    },
  },
  {
    model: 'petrainer998dr', preamble: [1500, 750], symbols: 42, bits: 40, bit: ([h, l]) => h > l,
    parse(v) {
      const channel = field(v, 36, 4), typeVal = field(v, 32, 4);
      const type = { 1: 'shock', 2: 'vibrate', 4: 'sound', 8: 'light' }[typeVal];
      return { id: field(v, 16, 16), channel: channel === 0b1000 ? 1 : channel === 0b1111 ? 2 : channel, type, intensity: field(v, 8, 8),
        ok: field(v, 4, 4) === reverseInverseNibble(typeVal) && field(v, 0, 4) === reverseInverseNibble(channel) };
    },
  },
  {
    model: 'wellturnt330', preamble: [960, 790], symbols: 43, bits: 41, bit: ([, l]) => l > 780,
    parse(v) {
      const data = v >> 1n, typeVal = (field(data, 32, 4) << 4) | field(data, 4, 4);
      const type = { 0x61: 'shock', 0x72: 'vibrate', 0x84: 'sound' }[typeVal];
      return { id: field(data, 16, 16), channel: field(data, 36, 4), type, intensity: field(data, 8, 8), ok: (v & 1n) === 0n && field(data, 36, 4) === field(data, 0, 4) };
    },
  },
  {
    model: 'd80', preamble: [1900, 4000], symbols: 42, bits: 40, bit: ([h, l]) => h > l,
    parse(v) {
      const payload = v >> 8n;
      const type = { 1: 'shock', 2: 'vibrate', 3: 'sound' }[field(payload, 6, 2)];
      // four bits on the air: the firmware maps 1-100 onto 1-15
      return { id: field(payload, 8, 16), channel: field(payload, 4, 2), type, intensity: field(payload, 0, 4), intensityMax: 15,
        ok: field(payload, 24, 8) === 0x04 && sum8(payload, 4) === field(v, 0, 8) };
    },
  },
];

/**
 * One transmission as an OpenShock command, or null when it is no frame of these protocols.
 * Returns { model, id, type, intensity, channel?, intensityMax?, ok }.
 */
export function decode(symbols, tickPs) {
  const p = pulses(symbols, tickPs);
  if (p.length === 0) return null;
  for (const proto of PROTOCOLS) {
    if (p.length !== proto.symbols || !near(p[0][0], proto.preamble[0]) || !near(p[0][1], proto.preamble[1])) continue;
    let v = 0n;
    for (let i = 1; i <= proto.bits; i++) v = (v << 1n) | (proto.bit(p[i]) ? 1n : 0n);
    return { model: proto.model, intensityMax: proto.model === 'caixianlin' ? 99 : 100, ...proto.parse(v) };
  }
  return null;
}
